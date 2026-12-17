use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;

/// Faux École Directe : une réponse par requête, requêtes enregistrées.
fn stub(responses: Vec<(&'static str, String)>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}/v3", listener.local_addr().unwrap().port());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for (extra, body) in responses {
            let Ok((stream, _)) = listener.accept() else { return };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap_or(0);
                }
                head += &line;
            }
            let mut payload = vec![0; length];
            reader.read_exact(&mut payload).unwrap();
            log.lock().unwrap().push(head + "\r\n" + &String::from_utf8_lossy(&payload));
            let mut out = stream;
            let _ = write!(out, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{extra}connection: close\r\n\r\n{body}", body.len());
        }
    });
    (base, seen)
}

fn b64(s: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(s)
}

#[test]
fn ecole_directe_question_then_data_without_secret_on_disk() {
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    let account = r#"{"code":200,"token":"","data":{"accounts":[{"id":42,"typeCompte":"E","main":true,"prenom":"Léa","nom":"Martin","nomEtablissement":"Lycée Test","profile":{"classe":{"libelle":"Première 3"}}}]}}"#;
    let homework = format!(r#"{{"code":200,"data":{{"{d}":[{{"idDevoir":7,"matiere":"MATHÉMATIQUES","effectue":false,"interrogation":true}}],"2000-01-01":[{{"idDevoir":1,"matiere":"Ancien"}}]}}}}"#, d = today() + chrono::Duration::days(1));
    let day = format!(r#"{{"code":200,"data":{{"matieres":[{{"aFaire":{{"idDevoir":7,"contenu":"{}"}}}}]}}}}"#, b64("<p>Exercices 12 et 13 page 45</p>"));
    let (base, seen) = stub(vec![
        ("set-cookie: GTK=gtk-1; path=/\r\n", "".into()),
        ("", r#"{"code":250,"token":"","data":{}}"#.into()),
        ("", format!(r#"{{"code":200,"data":{{"question":"{}","propositions":["{}","{}"]}}}}"#, b64("Quelle est votre année de naissance ?"), b64("2008"), b64("2009"))),
        ("", r#"{"code":200,"data":{"cn":"CN1","cv":"CV1"}}"#.into()),
        ("set-cookie: GTK=gtk-2; path=/\r\n", "".into()),
        ("x-token: jeton-ed\r\n", account.into()),
        ("", r#"{"code":200,"data":[{"start_date":"2026-12-17 08:00","end_date":"2026-12-17 09:00","matiere":"PHYSIQUE-CHIMIE","prof":"M. X","salle":"B12","isAnnule":false}]}"#.into()),
        ("", homework),
        ("", day),
        ("", r#"{"code":200,"data":{"periodes":[{"codePeriode":"A001","periode":"1er Trimestre"}],"notes":[{"date":"2026-11-20","libelleMatiere":"ANGLAIS","devoir":"Oral","valeur":"16","noteSur":"20","coef":"1","codePeriode":"A001"}]}}"#.into()),
    ]);
    unsafe { std::env::set_var("STUDYDESK_ED_BASE", &base) };
    let root = tempfile::tempdir().unwrap();
    let r = call(root.path(), "edLogin", json!({"identifiant": "lea.martin", "motdepasse": "mot-de-passe-test"})).unwrap();
    assert_eq!(r["state"], "question");
    assert_eq!(r["choices"], json!(["2008", "2009"]));
    let r = call(root.path(), "edAnswer", json!({"choice": 1})).unwrap();
    assert_eq!(r["state"], "connected", "{r}");
    let d = &r["data"];
    assert_eq!(d["student"]["name"], "Léa Martin");
    assert_eq!(d["lessons"][0]["start"], "2026-12-17T08:00");
    assert_eq!(d["homework"].as_array().unwrap().len(), 1, "les devoirs passés sont ignorés");
    assert_eq!(d["homework"][0]["text"], "Exercices 12 et 13 page 45");
    assert_eq!(d["homework"][0]["test"], true);
    assert_eq!(d["grades"][0]["period"], "1er Trimestre");

    let log = seen.lock().unwrap().join("\n=====\n");
    assert!(log.contains("x-gtk: gtk-1") && log.contains("x-gtk: gtk-2"), "GTK renvoyé à chaque connexion");
    let answer = log.split("=====").nth(3).unwrap();
    assert!(answer.contains("doubleauth.awp?verbe=post") && answer.contains(&b64("2009").replace('=', "%3D")));
    let final_login = log.split("=====").nth(5).unwrap();
    assert!(final_login.contains("%22cn%22%3A%22CN1%22") && final_login.contains("%22fa%22"));
    assert!(log.split("=====").nth(6).unwrap().contains("x-token: jeton-ed"));

    // Aucun secret dans les fichiers ; tout est dans le Trousseau.
    for f in ["school.json", "school-cache.json"] {
        let text = std::fs::read_to_string(root.path().join(f)).unwrap();
        for secret in ["mot-de-passe-test", "CN1", "CV1", "jeton-ed"] {
            assert!(!text.contains(secret), "{secret} dans {f}");
        }
    }
    // (Le Trousseau factice de `keyring` ne conserve rien d'un accès à l'autre.)

    call(root.path(), "disconnect", json!({"platform": "ed"})).unwrap();
    assert_eq!(read(root.path(), "school.json"), json!({}));
}

#[test]
fn refused_password_is_not_retried() {
    let (base, seen) = stub(vec![
        ("set-cookie: GTK=g; path=/\r\n", "".into()),
        ("", r#"{"code":505,"token":"","message":"Mot de passe invalide !","data":{"accounts":[]}}"#.into()),
    ]);
    let mut ed = Ed::new(&base);
    let e = ed.login("x", "mauvais-mdp", &[]).err().unwrap();
    assert!(e.contains("refusé") && !e.contains("mauvais-mdp"));
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(seen.lock().unwrap().len(), 2, "une seule tentative");
}

#[test]
fn totp_waits_for_student_then_uses_fresh_gtk_and_family_child() {
    let family = json!({"code":200,"data":{"accounts":[
        {"id":1,"typeCompte":"E"},
        {"main":true,"id":2,"typeCompte":"F","nomEtablissement":"Collège",
         "profile":{"eleves":[{"id":7,"prenom":"Camille","classe":{"libelle":"3e"}},{"id":8}]}}
    ]}});
    let (base, seen) = stub(vec![
        ("set-cookie: GTK=avant\r\n", "".into()),
        ("2fa-token: exemple\r\n", json!({"code":250,"data":{"totp":true}}).to_string()),
        ("set-cookie: GTK=apres\r\n", "".into()),
        ("x-token: exemple\r\n", family.to_string()),
        ("", json!({"code":200,"data":{"notes":[]}}).to_string()),
    ]);
    let mut ed = Ed::new(&base);
    assert!(matches!(ed.login("", "", &[]), Ok(Login::Totp)));
    assert_eq!(seen.lock().unwrap().len(), 2);
    let code = format!("{:06}", rand::random::<u32>() % 1_000_000);
    let Login::Connected { student_id, student } = ed.totp("", "", &code).unwrap() else { panic!() };
    assert_eq!(student_id, 7);
    assert_eq!(student, json!({"name":"Camille","classe":"3e","school":"Collège"}));
    ed.grades(student_id).unwrap();
    let requests = seen.lock().unwrap();
    assert_eq!(requests.len(), 5);
    assert!(requests[2].starts_with("GET /v3/login.awp?gtk=1"));
    assert!(requests[3].contains("x-gtk: apres") && requests[3].contains("2fa-token: exemple"));
    let body = requests[3].split_once("\r\n\r\n").unwrap().1;
    let (_, data) = url::form_urlencoded::parse(body.as_bytes()).next().unwrap();
    let payload: Value = serde_json::from_str(&data).unwrap();
    assert!(payload["fa"] == json!([{"cn":"","cv":code}]));
    assert!(requests[4].contains("/eleves/7/notes.awp") && !requests[4].contains(&code));
}

#[test]
fn family_needs_an_associated_child() {
    let (base, _) = stub(vec![
        ("", "".into()),
        ("x-token: exemple\r\n", json!({"code":200,"data":{"accounts":[
            {"typeCompte":"F","profile":{"eleves":[]}}
        ]}}).to_string()),
    ]);
    let error = Ed::new(&base).login("", "", &[]).err().unwrap();
    assert!(error.contains("élève associé"));
}

#[test]
fn expired_session_stops_even_during_homework_details() {
    for code in [520, 521, 525] {
        let day = today();
        let (base, seen) = stub(vec![
            ("", json!({"code":200,"data":{(day.to_string()):[{"idDevoir":1}]}}).to_string()),
            ("", json!({"code":code,"message":"texte externe"}).to_string()),
            ("", "{}".into()),
        ]);
        let mut ed = Ed::new(&base);
        ed.token = Some("exemple".into());
        let error = ed.homework(7, day, 2).unwrap_err();
        assert!(error.contains("expiré") && !error.contains("externe"));
        assert_eq!(seen.lock().unwrap().len(), 2);
    }
}

#[test]
fn incomplete_login_and_refused_answer_stop_immediately() {
    let (base, _) = stub(vec![("", "".into()), ("", r#"{"code":200,"data":{}}"#.into())]);
    assert!(Ed::new(&base).login("", "", &[]).err().unwrap().contains("jeton absent"));
    let (base, seen) = stub(vec![("", r#"{"code":505,"data":{"cn":"x","cv":"y"}}"#.into()), ("", "".into())]);
    let mut fa = vec![];
    assert!(Ed::new(&base).answer("", "", &mut fa, "").is_err());
    assert!(fa.is_empty());
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn accepted_question_distinguishes_final_login_failure_without_retry() {
    let (base, seen) = stub(vec![
        ("", json!({"code":200,"data":{"cn":uuid::Uuid::new_v4().to_string(),
            "cv":uuid::Uuid::new_v4().to_string()}}).to_string()),
        ("", "{}".into()),
        ("", json!({"code":517,"message":"texte externe"}).to_string()),
    ]);
    let err = Ed::new(&base).answer("", "", &mut vec![], "").err().unwrap();
    assert!(err.contains("connexion finale") && err.contains("version"));
    assert!(!err.contains("texte externe"));
    assert_eq!(seen.lock().unwrap().len(), 3);
}

#[test]
fn empty_confirmation_stops_before_final_login() {
    let (base, seen) = stub(vec![
        ("", json!({"code":200,"data":{"cn":"","cv":""}}).to_string()),
    ]);
    let mut fa = vec![];
    let err = Ed::new(&base).answer("", "", &mut fa, "").err().unwrap();
    assert!(err.contains("incomplète"));
    assert!(fa.is_empty());
    assert_eq!(seen.lock().unwrap().len(), 1);
}
