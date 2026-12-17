//! Client École Directe en lecture seule (API non officielle, docs/ecole.md).
//! Séquence de connexion reprise du serveur EcoleDirecteMCP (licence MIT) qui
//! fonctionne aujourd'hui. Aucun secret n'est journalisé ni renvoyé dans une erreur.
use base64::Engine;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

pub const BASE: &str = "https://api.ecoledirecte.com/v3";
/// Version de l'application web envoyée dans `v=` : à mettre à jour si École Directe la refuse (code 517).
pub const ED_VERSION: &str = "4.101.4";
const AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36";

pub struct Ed {
    base: String,
    http: ureq::Agent,
    cookies: BTreeMap<String, String>,
    gtk: Option<String>,
    pub token: Option<String>,
    twofa: Option<String>,
}

pub enum Login {
    Connected { student_id: i64, student: Value },
    Question { question: String, choices: Vec<(String, String)> },
    Totp,
}

fn network(e: ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "École Directe ne répond pas (délai dépassé).".into(),
        ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => "École Directe est injoignable : vérifiez la connexion.".into(),
        _ => "Échec de la connexion à École Directe.".into(),
    }
}

fn decode64(v: &Value) -> String {
    v.as_str()
        .and_then(|s| base64::engine::general_purpose::STANDARD.decode(s).ok())
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

impl Ed {
    pub fn new(base: &str) -> Self {
        Ed {
            base: base.trim_end_matches('/').to_owned(),
            http: ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(30)))
                .http_status_as_error(false)
                .max_redirects(0)
                .build()
                .into(),
            cookies: BTreeMap::new(),
            gtk: None,
            token: None,
            twofa: None,
        }
    }

    fn capture(&mut self, resp: &ureq::http::Response<ureq::Body>) {
        let h = resp.headers();
        let get = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).filter(|v| !v.is_empty()).map(str::to_owned);
        if let Some(v) = get("x-gtk") {
            self.gtk = Some(v);
        }
        if let Some(v) = get("x-token") {
            self.token = Some(v);
        }
        if let Some(v) = get("2fa-token") {
            self.twofa = Some(v);
        }
        for v in h.get_all("set-cookie") {
            if let Ok(line) = v.to_str()
                && let Some((name, value)) = line.split(';').next().and_then(|p| p.split_once('='))
            {
                self.cookies.insert(name.trim().to_owned(), value.trim().to_owned());
            }
        }
    }

    fn headers<B>(&self, mut req: ureq::RequestBuilder<B>, gtk: bool) -> ureq::RequestBuilder<B> {
        req = req.header("user-agent", AGENT).header("accept", "application/json, text/plain, */*");
        let cookie = self.cookies.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
        if !cookie.is_empty() {
            req = req.header("cookie", &cookie);
        }
        if gtk && let Some(g) = self.gtk.as_ref().or(self.cookies.get("GTK")) {
            req = req.header("x-gtk", g);
        }
        if let Some(t) = &self.token {
            req = req.header("x-token", t);
        }
        if let Some(t) = &self.twofa {
            req = req.header("2fa-token", t);
        }
        req
    }

    /// Cookie anti-falsification demandé avant chaque connexion.
    fn bootstrap(&mut self) -> Result<()> {
        self.gtk = None;
        let url = format!("{}/login.awp?gtk=1&v={ED_VERSION}", self.base);
        let req = self.headers(self.http.get(&url), true);
        let mut resp = req.call().map_err(network)?;
        self.capture(&resp);
        if let Ok(body) = resp.body_mut().read_json::<Value>()
            && let Some(t) = body["token"].as_str().filter(|t| !t.is_empty())
        {
            self.gtk = Some(t.to_owned());
        }
        Ok(())
    }

    fn post(&mut self, path: &str, data: &Value, gtk: bool) -> Result<Value> {
        let sep = if path.contains('?') { '&' } else { '?' };
        let url = format!("{}/{path}{sep}v={ED_VERSION}", self.base);
        let encoded: String = url::form_urlencoded::byte_serialize(data.to_string().as_bytes()).collect();
        let req = self.headers(self.http.post(&url), gtk).header("content-type", "application/x-www-form-urlencoded");
        let mut resp = req.send(format!("data={encoded}")).map_err(network)?;
        self.capture(&resp);
        resp.body_mut().read_json().map_err(|_| "Réponse École Directe illisible.".to_owned())
    }

    fn handle(&mut self, body: Value) -> Result<Login> {
        match body["code"].as_i64().unwrap_or(0) {
            200 => {
                if self.token.is_none() {
                    self.token = body["token"].as_str().filter(|t| !t.is_empty()).map(str::to_owned);
                }
                if self.token.is_none() {
                    return Err("Connexion École Directe incomplète, jeton absent.".into());
                }
                account(&body["data"])
            }
            250 if body["data"]["totp"].as_bool() == Some(true) => Ok(Login::Totp),
            250 => {
                let d = self.post("connexion/doubleauth.awp?verbe=get", &json!({}), false)?;
                let question = decode64(&d["data"]["question"]);
                let choices: Vec<(String, String)> = d["data"]["propositions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p.as_str().map(|raw| (decode64(p), raw.to_owned())))
                    .collect();
                if d["code"].as_i64() != Some(200) || question.is_empty() || choices.is_empty() {
                    return Err("École Directe n’a pas fourni la question de sécurité. Réessayez plus tard.".into());
                }
                Ok(Login::Question { question, choices })
            }
            505 => Err("Identifiant ou mot de passe École Directe refusé.".into()),
            516 | 535 => Err("Compte École Directe bloqué ou établissement indisponible (vacances ?).".into()),
            517 => Err("École Directe a changé de version : StudyDesk doit être mis à jour.".into()),
            code => Err(format!("École Directe a refusé la connexion (code {code}).")),
        }
    }

    pub fn login(&mut self, identifiant: &str, motdepasse: &str, fa: &[Value]) -> Result<Login> {
        self.bootstrap()?;
        let body = self.post(
            "login.awp",
            &json!({"identifiant": identifiant, "motdepasse": motdepasse, "isReLogin": false, "uuid": "", "fa": fa}),
            true,
        )?;
        self.handle(body)
    }

    /// Réponse à la question de sécurité ; ajoute le couple cn/cv obtenu à `fa`.
    pub fn answer(&mut self, identifiant: &str, motdepasse: &str, fa: &mut Vec<Value>, choice: &str) -> Result<Login> {
        let d = self.post("connexion/doubleauth.awp?verbe=post", &json!({"choix": choice}), false)?;
        if d["code"] != 200 {
            return Err("Réponse refusée par École Directe. Reconnectez-vous pour obtenir une nouvelle question.".into());
        }
        let cn = d["data"]["cn"].as_str().filter(|v| !v.is_empty());
        let cv = d["data"]["cv"].as_str().filter(|v| !v.is_empty());
        let (Some(cn), Some(cv)) = (cn, cv) else {
            return Err("École Directe a renvoyé une validation incomplète. Connexion interrompue.".into());
        };
        fa.retain(|f| f["cn"].as_str() != Some(cn));
        fa.push(json!({"cn": cn, "cv": cv, "uniq": false}));
        if fa.len() > 10 {
            fa.remove(0);
        }
        let final_error = |error: String| {
            format!("Réponse de sécurité acceptée. Échec de la connexion finale. {error}")
        };
        self.bootstrap().map_err(final_error)?;
        let body = self.post(
            "login.awp",
            &json!({"identifiant": identifiant, "motdepasse": motdepasse, "isReLogin": false, "cn": cn, "cv": cv, "uuid": "", "fa": fa}),
            true,
        ).map_err(final_error)?;
        self.handle(body).map_err(final_error)
    }

    pub fn totp(&mut self, identifiant: &str, motdepasse: &str, code: &str) -> Result<Login> {
        self.bootstrap()?;
        let body = self.post(
            "login.awp",
            &json!({"identifiant": identifiant, "motdepasse": motdepasse, "isReLogin": false, "uuid": "", "fa": [{"cn": "", "cv": code}]}),
            true,
        )?;
        self.handle(body)
    }

    fn data(&mut self, path: &str, body: Value) -> Result<Value> {
        let r = self.post(path, &body, false)?;
        match r["code"].as_i64().unwrap_or(0) {
            200 => Ok(r["data"].clone()),
            520 | 521 | 525 => Err("La session École Directe a expiré. Synchronisez de nouveau.".into()),
            code => Err(format!("École Directe a refusé la demande (code {code}).")),
        }
    }

    pub fn lessons(&mut self, id: i64, from: chrono::NaiveDate, days: i64) -> Result<Vec<Value>> {
        let to = from + chrono::Duration::days(days);
        let d = self.data(
            &format!("E/{id}/emploidutemps.awp?verbe=get"),
            json!({"dateDebut": from.to_string(), "dateFin": to.to_string(), "avecTrous": false}),
        )?;
        let mut out: Vec<Value> = d
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                let start = c["start_date"].as_str()?.replacen(' ', "T", 1);
                Some(json!({
                    "start": start,
                    "end": c["end_date"].as_str().map(|e| e.replacen(' ', "T", 1)),
                    "subject": c["matiere"].as_str().or(c["text"].as_str()).unwrap_or(""),
                    "teacher": c["prof"].as_str().unwrap_or(""),
                    "room": c["salle"].as_str().unwrap_or(""),
                    "cancelled": c["isAnnule"].as_bool().unwrap_or(false),
                    "status": if c["isModifie"].as_bool() == Some(true) { Some("Modifié") } else { None },
                }))
            })
            .collect();
        out.sort_by(|x, y| x["start"].as_str().cmp(&y["start"].as_str()));
        Ok(out)
    }

    pub fn homework(&mut self, id: i64, from: chrono::NaiveDate, days: i64) -> Result<Vec<Value>> {
        let to = from + chrono::Duration::days(days);
        let d = self.data(&format!("Eleves/{id}/cahierdetexte.awp?verbe=get"), json!({}))?;
        let mut out = vec![];
        for (day, list) in d.as_object().into_iter().flatten() {
            let Ok(due) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") else { continue };
            if due < from || due > to {
                continue;
            }
            // Le texte des devoirs n'est donné que jour par jour.
            let mut texts = BTreeMap::new();
            let detail = self.data(&format!("Eleves/{id}/cahierdetexte/{day}.awp?verbe=get"), json!({}))?;
            for m in detail["matieres"].as_array().into_iter().flatten() {
                if let Some(i) = m["aFaire"]["idDevoir"].as_i64().or(m["id"].as_i64()) {
                    texts.insert(i, crate::pronote::plain(&decode64(&m["aFaire"]["contenu"])));
                }
            }
            for a in list.as_array().into_iter().flatten() {
                out.push(json!({
                    "due": day,
                    "subject": a["matiere"].as_str().unwrap_or(""),
                    "text": a["idDevoir"].as_i64().and_then(|i| texts.get(&i)).cloned().unwrap_or_default(),
                    "done": a["effectue"].as_bool().unwrap_or(false),
                    "test": a["interrogation"].as_bool().unwrap_or(false),
                }));
            }
        }
        out.sort_by(|x, y| x["due"].as_str().cmp(&y["due"].as_str()));
        Ok(out)
    }

    pub fn grades(&mut self, id: i64) -> Result<Vec<Value>> {
        let d = self.data(&format!("eleves/{id}/notes.awp?verbe=get"), json!({"anneeScolaire": ""}))?;
        let names: BTreeMap<String, String> = d["periodes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| Some((p["codePeriode"].as_str()?.to_owned(), p["periode"].as_str().unwrap_or("").to_owned())))
            .collect();
        let mut out: Vec<Value> = d["notes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|n| {
                let period = n["codePeriode"].as_str().unwrap_or("");
                json!({
                    "date": n["date"].as_str(),
                    "subject": n["libelleMatiere"].as_str().unwrap_or(""),
                    "title": n["devoir"].as_str().unwrap_or(""),
                    "value": n["valeur"].as_str().unwrap_or(""),
                    "outOf": n["noteSur"].as_str().unwrap_or(""),
                    "coefficient": n["coef"].as_str(),
                    "classAverage": n["moyenneClasse"].as_str(),
                    "period": names.get(period).cloned().unwrap_or_else(|| period.to_owned()),
                })
            })
            .collect();
        out.sort_by(|x, y| y["date"].as_str().cmp(&x["date"].as_str()));
        Ok(out)
    }
}

/// Le compte élève connecté (ou le premier enfant d'un compte famille).
fn account(data: &Value) -> Result<Login> {
    let accounts = data["accounts"].as_array().cloned().unwrap_or_default();
    let acc = accounts.iter().find(|a| a["main"].as_bool() == Some(true)).or(accounts.first()).ok_or("Aucun compte trouvé sur École Directe.")?;
    let school = acc["nomEtablissement"].as_str().unwrap_or("");
    if acc["typeCompte"].as_str() == Some("E") {
        let name = format!("{} {}", acc["prenom"].as_str().unwrap_or(""), acc["nom"].as_str().unwrap_or(""));
        return Ok(Login::Connected {
            student_id: acc["id"].as_i64().ok_or("Compte École Directe incomplet.")?,
            student: json!({"name": name.trim(), "classe": acc["profile"]["classe"]["libelle"].as_str().unwrap_or(""), "school": school}),
        });
    }
    let child = acc["profile"]["eleves"].as_array().and_then(|e| e.first()).ok_or("Ce compte École Directe n’a pas d’élève associé.")?;
    let name = format!("{} {}", child["prenom"].as_str().unwrap_or(""), child["nom"].as_str().unwrap_or(""));
    Ok(Login::Connected {
        student_id: child["id"].as_i64().ok_or("Compte élève incomplet.")?,
        student: json!({"name": name.trim(), "classe": child["classe"]["libelle"].as_str().unwrap_or(""), "school": school}),
    })
}
