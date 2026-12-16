use super::*;

fn h16(s: &str) -> [u8; 16] {
    hex::decode(s).unwrap().try_into().unwrap()
}

#[test]
fn aes_matches_openssl_reference_vectors() {
    // Vecteurs produits par `openssl enc -aes-128-cbc` (PKCS#7).
    assert_eq!(md5(b""), h16("d41d8cd98f00b204e9800998ecf8427e"));
    assert_eq!(hex::encode(aes_encrypt(&md5(b""), &[0; 16], b"1")), "3fa959b13967e0ef176069e01e23c8d7");
    let (k, iv) = (md5(b"1234"), md5(b"abc"));
    assert_eq!(iv, h16("900150983cd24fb0d6963f7d28e17f72"));
    assert_eq!(hex::encode(aes_encrypt(&k, &iv, b"demonstration")), "206ea7827411553c11dac3d5fc984b85");
    let long = b"Bonjour Pronote, un message plus long que seize octets.";
    let c = aes_encrypt(&k, &[0; 16], long);
    assert_eq!(
        hex::encode(&c),
        "078cbe408118d03531a3b47e3e27202f625c8357b25c88954f4b25e7238da0280ca92239ef6569e59290efb85e89fd5d4759db2a1a4cb04823beb46a97a8527e"
    );
    assert_eq!(aes_decrypt(&k, &[0; 16], &c).unwrap(), long);
    assert!(aes_decrypt(&md5(b"0000"), &[0; 16], &c).is_err(), "une mauvaise clé est détectée");
}

#[test]
fn deflate_is_raw_and_reversible() {
    let data = hex::encode(br#"{"data":{"Uuid":"x"}}"#);
    let packed = deflate(data.as_bytes());
    assert_ne!(packed[0], 0x78, "pas d'en-tête zlib");
    assert_eq!(inflate(&packed).unwrap(), data.as_bytes());
}

#[test]
fn rsa_block_has_key_size() {
    assert_eq!(rsa_encrypt(&[7; 16]).unwrap().len(), 128);
}

#[test]
fn start_page_and_urls() {
    let html = "<body onload=\"try { Start ({h:'1234567',a:3,d:true,CrA:true,CoA:true,http:true}) } catch (e) {}\">";
    let a = parse_start(html).unwrap();
    assert_eq!((a["h"].as_str(), a["a"].as_str()), ("1234567", "3"));
    assert!(truthy(&a, "CrA") && truthy(&a, "http") && !truthy(&a, "absent"));
    assert!(parse_start("<html>Connexion</html>").is_err());
    assert_eq!(
        mobile_url("https://0000000a.index-education.net/pronote/eleve.html?login=true").unwrap(),
        "https://0000000a.index-education.net/pronote/mobile.eleve.html?fd=1&bydlg=A6ABB224-12DD-4E31-AD3E-8A39A1C2C335&login=true"
    );
    assert!(check_url("http://exemple.fr/pronote/eleve.html").is_err());
    assert!(check_url("https://exemple.fr/pronote/").is_err());
    assert_eq!(en_bytes("1,2,255").unwrap(), vec![1, 2, 255]);
    assert_eq!(grade("|1"), "Absent");
    assert_eq!(grade("15,5"), "15,5");
}

#[test]
fn qr_code_needs_the_right_pin() {
    let key = md5(b"4321");
    let qr = json!({
        "login": hex::encode(aes_encrypt(&key, &[0; 16], b"eleve")),
        "jeton": hex::encode(aes_encrypt(&key, &[0; 16], b"jeton-secret")),
        "url": "http://127.0.0.1:9/pronote/eleve.html",
    });
    let refused = qr_login(&qr, "1111", "uuid").err().unwrap();
    assert!(refused.contains("4 chiffres"), "{refused}");
    assert!(!refused.contains("jeton-secret"));
    // Bon code : le déchiffrement passe, l'échec vient ensuite du réseau (port 9 fermé).
    let network = qr_login(&qr, "4321", "uuid").err().unwrap();
    assert!(network.contains("injoignable") || network.contains("Échec"), "{network}");
}

/// Serveur de démonstration public d'Index Éducation, utilisé par les tests de pronotepy.
/// À lancer explicitement : `cargo test --no-default-features -- --ignored pronote_demo`.
#[test]
#[ignore]
fn pronote_demo() {
    let mut s = Session::open("https://demo.index-education.net/pronote/eleve.html", false).unwrap();
    s.login("demonstration", "pronotevs", Mode::Normal, "", None).unwrap();
    assert!(!s.student()["name"].as_str().unwrap().is_empty());
    let monday = s.first_monday().unwrap();
    assert!(!s.lessons(monday + chrono::Duration::days(14), 7).unwrap().is_empty());
    assert!(!s.grades().unwrap().is_empty());
}

#[test]
fn server_errors_do_not_echo_free_text() {
    let refused = json!({"Erreur":{"G":999,"Titre":"texte externe"}});
    assert_eq!(check_answer(&refused).unwrap_err(), "Pronote a refusé la demande.");
    assert!(check_answer(&json!({"Erreur":{"G":22}})).unwrap_err().contains("expiré"));
    assert!(check_answer(&json!([])).is_err());
    assert!(check_answer(&json!({"dataSec":{"data":{}}})).is_ok());
}
