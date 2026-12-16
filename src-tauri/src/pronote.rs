//! Client Pronote en lecture seule, réécrit d'après pronotepy (licence MIT).
//! Protocole : docs/ecole.md. Aucun secret n'est journalisé ni renvoyé dans une erreur.
use aes::Aes128;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit, generic_array::GenericArray};
use base64::Engine;
use md5::{Digest, Md5};
use serde_json::{Value, json};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

const RSA_MODULUS: &[u8] = b"130337874517286041778445012253514395801341480334668979416920989365464528904618150245388048105865059387076357492684573172203245221386376405947824377827224846860699130638566643129067735803555082190977267155957271492183684665050351182476506458843580431717209261903043895605014125081521285387341454154194253026277";
const MOBILE_QUERY: &str = "fd=1&bydlg=A6ABB224-12DD-4E31-AD3E-8A39A1C2C335&login=true";
const DESKTOP_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
const DEVICE_NAME: &str = "StudyDesk AI";

// ---------- Chiffrement ----------

pub fn md5(data: &[u8]) -> [u8; 16] {
    Md5::digest(data).into()
}

pub fn aes_encrypt(key: &[u8; 16], iv: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let cipher = Aes128::new(GenericArray::from_slice(key));
    let pad = 16 - data.len() % 16;
    let mut buf = data.to_vec();
    buf.extend(std::iter::repeat_n(pad as u8, pad));
    let mut prev = *iv;
    for chunk in buf.chunks_mut(16) {
        for (b, p) in chunk.iter_mut().zip(prev) {
            *b ^= p;
        }
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.encrypt_block(&mut block);
        chunk.copy_from_slice(&block);
        prev.copy_from_slice(chunk);
    }
    buf
}

pub fn aes_decrypt(key: &[u8; 16], iv: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let bad = || "Déchiffrement impossible (clé ou code incorrect).".to_owned();
    if data.is_empty() || data.len() % 16 != 0 {
        return Err(bad());
    }
    let cipher = Aes128::new(GenericArray::from_slice(key));
    let mut prev = *iv;
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.chunks(16) {
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.decrypt_block(&mut block);
        out.extend(block.iter().zip(prev).map(|(b, p)| b ^ p));
        prev.copy_from_slice(chunk);
    }
    let pad = *out.last().ok_or_else(bad)? as usize;
    if pad == 0 || pad > 16 || out[out.len() - pad..].iter().any(|&b| b as usize != pad) {
        return Err(bad());
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

fn rsa_encrypt(data: &[u8]) -> Result<Vec<u8>> {
    let n = rsa::BigUint::parse_bytes(RSA_MODULUS, 10).ok_or("Clé RSA invalide.")?;
    let key = rsa::RsaPublicKey::new(n, rsa::BigUint::from(65537u32)).map_err(|e| e.to_string())?;
    key.encrypt(&mut rand::thread_rng(), rsa::Pkcs1v15Encrypt, data)
        .map_err(|e| e.to_string())
}

pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(6));
    enc.write_all(data).expect("écriture en mémoire");
    enc.finish().expect("écriture en mémoire")
}

pub fn inflate(data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::DeflateDecoder::new(data)
        .read_to_end(&mut out)
        .map_err(|_| "Réponse Pronote illisible.".to_owned())?;
    Ok(out)
}

/// "1,2,3" -> [1, 2, 3] (clé de session envoyée par Pronote).
fn en_bytes(text: &str) -> Result<Vec<u8>> {
    text.split(',')
        .map(|n| n.trim().parse::<u8>().map_err(|_| "Clé de session Pronote invalide.".to_owned()))
        .collect()
}

// ---------- Adresses ----------

/// Accepte seulement https (ou http sur ce Mac, pour les tests).
pub fn check_url(raw: &str) -> Result<url::Url> {
    let u = url::Url::parse(raw.trim()).map_err(|_| "Adresse Pronote invalide.".to_owned())?;
    let local = matches!(u.host_str(), Some("localhost" | "127.0.0.1"));
    if !(u.scheme() == "https" || (u.scheme() == "http" && local)) || !u.username().is_empty() || u.password().is_some() {
        return Err("L’adresse Pronote doit commencer par https://.".into());
    }
    if !u.path().ends_with(".html") {
        return Err("Collez l’adresse de la page élève, par exemple https://…/pronote/eleve.html.".into());
    }
    Ok(u)
}

/// Adresse de l'espace mobile, avec les paramètres attendus par l'appli.
pub fn mobile_url(raw: &str) -> Result<String> {
    let mut u = check_url(raw)?;
    let mut parts: Vec<String> = u.path().split('/').map(str::to_owned).collect();
    if let Some(last) = parts.last_mut()
        && !last.starts_with("mobile.")
    {
        *last = format!("mobile.{last}");
    }
    u.set_path(&parts.join("/"));
    u.set_query(Some(MOBILE_QUERY));
    u.set_fragment(None);
    Ok(u.to_string())
}

fn parse_start(html: &str) -> Result<BTreeMap<String, String>> {
    let mut rest = html;
    while let Some(i) = rest.find("Start") {
        let after = rest[i + 5..].trim_start_matches(' ');
        if let Some(body) = after.strip_prefix("({")
            && let Some(end) = body.find('}')
        {
            let mut attrs = BTreeMap::new();
            for pair in body[..end].split(',') {
                if let Some((k, v)) = pair.split_once(':') {
                    let clean = |s: &str| s.trim().trim_matches(['\'', '"']).to_owned();
                    attrs.insert(clean(k), clean(v));
                }
            }
            if attrs.contains_key("h") && attrs.contains_key("a") {
                return Ok(attrs);
            }
        }
        rest = &rest[i + 5..];
    }
    Err("Cette page n’est pas une page de connexion Pronote. Vérifiez l’adresse (elle se termine par eleve.html).".into())
}

// ---------- Session ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Normal,
    QrCode,
    Token,
}

pub struct Session {
    http: ureq::Agent,
    root: String,
    url: String,
    mobile: bool,
    cookies: BTreeMap<String, String>,
    h: String,
    a: i64,
    crypt: bool,
    compress: bool,
    key: [u8; 16],
    iv: [u8; 16],
    no: u64,
    pub params: Value,
    pub user: Value,
}

fn truthy(attrs: &BTreeMap<String, String>, key: &str) -> bool {
    attrs.get(key).is_some_and(|v| !v.is_empty())
}

fn network(e: ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "Pronote ne répond pas (délai dépassé).".into(),
        ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => "Pronote est injoignable : vérifiez l’adresse et la connexion.".into(),
        _ => "Échec de la connexion à Pronote.".into(),
    }
}

// Le texte libre du serveur peut contenir des données de connexion.
fn check_answer(answer: &Value) -> Result<()> {
    if let Some(e) = answer.get("Erreur") {
        return Err(match e["G"].as_i64() {
            Some(25) => "Trop de tentatives de connexion : attendez quelques minutes avant de réessayer.",
            Some(10 | 22) => "La session Pronote a expiré. Reconnectez-vous.",
            _ => "Pronote a refusé la demande.",
        }.into());
    }
    if answer["dataSec"].is_null() {
        return Err("Réponse Pronote incomplète.".into());
    }
    Ok(())
}

impl Session {
    /// Ouvre la page de connexion et met en place le chiffrement.
    pub fn open(url: &str, mobile: bool) -> Result<Self> {
        check_url(url)?;
        let (root, _) = url.split_once('?').map_or(url, |(p, _)| p).rsplit_once('/').ok_or("Adresse Pronote invalide.")?;
        let http: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .max_redirects(5)
            .build()
            .into();
        let mut s = Session {
            http,
            root: root.to_owned(),
            url: url.to_owned(),
            mobile,
            cookies: BTreeMap::new(),
            h: String::new(),
            a: 0,
            crypt: false,
            compress: false,
            key: md5(b""),
            iv: [0; 16],
            no: 1,
            params: Value::Null,
            user: Value::Null,
        };
        let mut resp = s.http.get(url).header("user-agent", s.agent()).call().map_err(network)?;
        s.keep_cookies(&resp);
        let html = resp.body_mut().read_to_string().map_err(|_| "Page Pronote illisible.".to_owned())?;
        if html.contains("adresse IP") && html.contains("suspendu") {
            return Err("Pronote a suspendu temporairement cette adresse IP. Réessayez plus tard.".into());
        }
        let attrs = parse_start(&html)?;
        s.h = attrs["h"].clone();
        s.a = attrs["a"].parse().map_err(|_| "Espace Pronote inconnu.".to_owned())?;
        s.crypt = truthy(&attrs, "CrA");
        s.compress = truthy(&attrs, "CoA");
        let iv_temp: [u8; 16] = rand::random();
        let sent = if truthy(&attrs, "http") { rsa_encrypt(&iv_temp)? } else { iv_temp.to_vec() };
        let uuid = base64::engine::general_purpose::STANDARD.encode(sent);
        let resp = s.call("FonctionParametres", json!({"data": {"Uuid": uuid, "identifiantNav": null}}), Some(md5(&iv_temp)))?;
        s.params = resp["dataSec"]["data"].clone();
        Ok(s)
    }

    fn agent(&self) -> &'static str {
        if self.mobile { "iPhone" } else { DESKTOP_AGENT }
    }

    fn keep_cookies(&mut self, resp: &ureq::http::Response<ureq::Body>) {
        for v in resp.headers().get_all("set-cookie") {
            if let Ok(line) = v.to_str()
                && let Some((name, value)) = line.split(';').next().and_then(|p| p.split_once('='))
            {
                self.cookies.insert(name.trim().to_owned(), value.trim().to_owned());
            }
        }
    }

    /// Un appel de fonction Pronote : chiffrement, compression et numérotation.
    pub fn call(&mut self, function: &str, payload: Value, new_iv: Option<[u8; 16]>) -> Result<Value> {
        let json_bytes = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
        let data = if self.compress {
            let packed = deflate(hex::encode(&json_bytes).as_bytes());
            let packed = if self.crypt { aes_encrypt(&self.key, &self.iv, &packed) } else { packed };
            Value::String(hex::encode_upper(packed))
        } else if self.crypt {
            Value::String(hex::encode_upper(aes_encrypt(&self.key, &self.iv, &json_bytes)))
        } else {
            payload
        };
        let no = hex::encode(aes_encrypt(&self.key, &self.iv, self.no.to_string().as_bytes()));
        let session: i64 = self.h.parse().map_err(|_| "Session Pronote invalide.".to_owned())?;
        let body = json!({"session": session, "no": no, "id": function, "dataSec": data});
        let target = format!("{}/appelfonction/{}/{}/{}", self.root, self.a, self.h, no);
        let cookie = self.cookies.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
        let mut req = self.http.post(&target).header("user-agent", self.agent());
        if !cookie.is_empty() {
            req = req.header("cookie", &cookie);
        }
        let mut resp = req.send_json(body).map_err(network)?;
        self.no += 2;
        self.keep_cookies(&resp);
        if !resp.status().is_success() {
            return Err(format!("Pronote a répondu par une erreur ({}).", resp.status().as_u16()));
        }
        let mut answer: Value = resp.body_mut().read_json().map_err(|_| "Réponse Pronote illisible.".to_owned())?;
        check_answer(&answer)?;
        if let Some(iv) = new_iv {
            self.iv = iv;
        }
        let raw = answer["dataSec"].take();
        let mut bytes = match (&raw, self.crypt || self.compress) {
            (Value::String(s), true) => hex::decode(s).map_err(|_| "Réponse Pronote illisible.".to_owned())?,
            _ => {
                answer["dataSec"] = raw;
                return Ok(answer);
            }
        };
        if self.crypt {
            bytes = aes_decrypt(&self.key, &self.iv, &bytes)?;
        }
        if self.compress {
            bytes = inflate(&bytes)?;
        }
        answer["dataSec"] = serde_json::from_slice(&bytes).map_err(|_| "Réponse Pronote illisible.".to_owned())?;
        Ok(answer)
    }

    fn post(&mut self, function: &str, onglet: Option<u32>, data: Option<Value>) -> Result<Value> {
        let mut payload = json!({});
        if let Some(o) = onglet {
            payload["Signature"] = json!({"onglet": o});
        }
        if let Some(d) = data {
            payload["data"] = d;
        }
        let r = self.call(function, payload, None)?;
        Ok(r["dataSec"]["data"].clone())
    }

    /// Connexion. Renvoie le jeton d'appli mobile quand Pronote en donne un.
    pub fn login(&mut self, username: &str, password: &str, mode: Mode, uuid: &str, pin: Option<&str>) -> Result<Option<String>> {
        let ident = json!({
            "genreConnexion": 0,
            "genreEspace": self.a,
            "identifiant": username,
            "pourENT": false,
            "enConnexionAuto": false,
            "demandeConnexionAuto": false,
            "demandeConnexionAppliMobile": mode == Mode::QrCode,
            "demandeConnexionAppliMobileJeton": mode == Mode::QrCode,
            "enConnexionAppliMobile": mode == Mode::Token,
            "uuidAppliMobile": if mode == Mode::Normal { "" } else { uuid },
            "loginTokenSAV": "",
        });
        let d = self.post("Identification", None, Some(ident))?;
        let challenge = d["challenge"].as_str().ok_or("Pronote n’a pas proposé de connexion.")?;
        let flag = |v: &Value| v.as_bool().unwrap_or(false) || v.as_i64().unwrap_or(0) != 0;
        let user = if flag(&d["modeCompLog"]) { username.to_lowercase() } else { username.to_owned() };
        let pass = if flag(&d["modeCompMdp"]) { password.to_lowercase() } else { password.to_owned() };
        let alea = d["alea"].as_str().unwrap_or("");
        let hashed = hex::encode_upper(Sha256::digest(format!("{alea}{pass}").as_bytes()));
        let auth_key = md5(format!("{user}{hashed}").as_bytes());
        let ch = hex::encode(aes_encrypt(&auth_key, &self.iv, challenge.as_bytes()));
        let auth = self.post("Authentification", None, Some(json!({"connexion": 0, "challenge": ch, "espace": self.a})))?;
        let Some(cle) = auth["cle"].as_str() else {
            return Err(match mode {
                Mode::QrCode => "QR code refusé : il est peut-être expiré (valable 10 minutes) ou le code à 4 chiffres est faux.".into(),
                Mode::Token => "La connexion enregistrée a expiré : reconnectez Pronote.".into(),
                Mode::Normal => "Identifiant ou mot de passe Pronote refusé.".into(),
            });
        };
        let work = aes_decrypt(&auth_key, &self.iv, &hex::decode(cle).map_err(|_| "Clé de session illisible.".to_owned())?)?;
        self.key = md5(&en_bytes(&String::from_utf8_lossy(&work))?);
        if let Some(v) = auth["actionsDoubleAuth"]["V"].as_str() {
            let actions: Vec<i64> = serde_json::from_str(v).unwrap_or_default();
            self.double_auth(actions.contains(&3), actions.contains(&5) || actions.contains(&3), pin)?;
        }
        let token = auth["jetonConnexionAppliMobile"].as_str().map(str::to_owned);
        self.user = self.post("ParametresUtilisateur", None, None)?;
        Ok(token)
    }

    fn double_auth(&mut self, verify_pin: bool, register: bool, pin: Option<&str>) -> Result<()> {
        let mut encrypted = None;
        if verify_pin {
            let pin = pin
                .filter(|p| !p.is_empty())
                .ok_or("Ce compte Pronote demande votre code PIN de sécurité : saisissez-le puis reconnectez-vous.")?;
            let enc = hex::encode(aes_encrypt(&self.key, &self.iv, pin.as_bytes()));
            let r = self.post("SecurisationCompteDoubleAuth", None, Some(json!({"action": 0, "codePin": enc})))?;
            if !r["result"].as_bool().unwrap_or(false) {
                return Err("Code PIN Pronote incorrect.".into());
            }
            encrypted = Some(enc);
        }
        if register {
            let mut d = json!({"action": 3, "avecIdentification": true, "strIdentification": DEVICE_NAME});
            if let Some(e) = encrypted {
                d["codePin"] = json!(e);
            }
            self.post("SecurisationCompteDoubleAuth", None, Some(d))?;
        }
        Ok(())
    }

    /// Demande à Pronote les données d'un QR code (pour passer au jeton après un mot de passe).
    pub fn request_qr(&mut self, pin: &str) -> Result<Value> {
        let mut d = self.post("JetonAppliMobile", Some(7), Some(json!({"code": pin})))?;
        let base = self.url.split_once('?').map_or(self.url.as_str(), |(p, _)| p).to_owned();
        d["url"] = json!(base);
        Ok(d)
    }

    // ---------- Données ----------

    fn first_monday(&self) -> Option<chrono::NaiveDate> {
        let v = self.params["General"]["PremierLundi"]["V"].as_str()?;
        chrono::NaiveDate::parse_from_str(v, "%d/%m/%Y").ok()
    }

    fn week(&self, day: chrono::NaiveDate) -> i64 {
        self.first_monday().map_or(1, |m| 1 + (day - m).num_days().div_euclid(7))
    }

    pub fn student(&self) -> Value {
        let r = &self.user["ressource"];
        json!({
            "name": r["L"].as_str().unwrap_or(""),
            "classe": r["classeDEleve"]["L"].as_str().unwrap_or(""),
            "school": r["Etablissement"]["V"]["L"].as_str().unwrap_or(""),
        })
    }

    pub fn lessons(&mut self, from: chrono::NaiveDate, days: i64) -> Result<Vec<Value>> {
        let res = self.user["ressource"].clone();
        let to = from + chrono::Duration::days(days);
        let mut out = vec![];
        for week in self.week(from)..=self.week(to) {
            let d = self.post(
                "PageEmploiDuTemps",
                Some(16),
                Some(json!({
                    "ressource": res, "Ressource": res,
                    "avecAbsencesEleve": false, "avecConseilDeClasse": true, "estEDTPermanence": false,
                    "avecAbsencesRessource": true, "avecDisponibilites": true, "avecInfosPrefsGrille": true,
                    "NumeroSemaine": week, "numeroSemaine": week,
                })),
            )?;
            for c in d["ListeCours"].as_array().into_iter().flatten() {
                let Some(start) = c["DateDuCours"]["V"].as_str().and_then(datetime) else { continue };
                if start.date() < from || start.date() > to {
                    continue;
                }
                let pick = |g: i64| {
                    c["ListeContenus"]["V"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|x| x["G"].as_i64() == Some(g))
                        .filter_map(|x| x["L"].as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                out.push(json!({
                    "start": start.format("%Y-%m-%dT%H:%M").to_string(),
                    "end": c["DateDuCoursFin"]["V"].as_str().and_then(datetime).map(|e| e.format("%Y-%m-%dT%H:%M").to_string()),
                    "subject": pick(16),
                    "teacher": pick(3),
                    "room": pick(17),
                    "cancelled": c["estAnnule"].as_bool().unwrap_or(false),
                    "status": c["Statut"].as_str(),
                }));
            }
        }
        out.sort_by(|x, y| x["start"].as_str().cmp(&y["start"].as_str()));
        Ok(out)
    }

    pub fn homework(&mut self, from: chrono::NaiveDate, days: i64) -> Result<Vec<Value>> {
        let to = from + chrono::Duration::days(days);
        let domain = format!("[{}..{}]", self.week(from), self.week(to));
        let d = self.post("PageCahierDeTexte", Some(88), Some(json!({"domaine": {"_T": 8, "V": domain}})))?;
        let mut out = vec![];
        for h in d["ListeTravauxAFaire"]["V"].as_array().into_iter().flatten() {
            let Some(due) = h["PourLe"]["V"].as_str().and_then(date) else { continue };
            if due < from || due > to {
                continue;
            }
            out.push(json!({
                "due": due.to_string(),
                "subject": h["Matiere"]["V"]["L"].as_str().unwrap_or(""),
                "text": plain(h["descriptif"]["V"].as_str().unwrap_or("")),
                "done": h["TAFFait"].as_bool().unwrap_or(false),
                "test": false,
            }));
        }
        out.sort_by(|x, y| x["due"].as_str().cmp(&y["due"].as_str()));
        Ok(out)
    }

    pub fn grades(&mut self) -> Result<Vec<Value>> {
        let periods = self.params["General"]["ListePeriodes"].as_array().cloned().unwrap_or_default();
        let mut out = vec![];
        for p in periods {
            let (Some(id), Some(name)) = (p["N"].as_str(), p["L"].as_str()) else { continue };
            let d = self.post("DernieresNotes", Some(198), Some(json!({"Periode": {"N": id, "L": name}})))?;
            for g in d["listeDevoirs"]["V"].as_array().into_iter().flatten() {
                out.push(json!({
                    "date": g["date"]["V"].as_str().and_then(date).map(|d| d.to_string()),
                    "subject": g["service"]["V"]["L"].as_str().unwrap_or(""),
                    "title": g["commentaire"].as_str().unwrap_or(""),
                    "value": grade(g["note"]["V"].as_str().unwrap_or("")),
                    "outOf": grade(g["bareme"]["V"].as_str().unwrap_or("")),
                    "coefficient": g["coefficient"].as_str().map(str::to_owned).or_else(|| g["coefficient"].as_f64().map(|c| c.to_string())),
                    "classAverage": g["moyenne"]["V"].as_str().map(grade),
                    "period": name,
                }));
            }
        }
        out.sort_by(|x, y| y["date"].as_str().cmp(&x["date"].as_str()));
        Ok(out)
    }
}

/// Connexion par QR code : le contenu du QR et le code à 4 chiffres choisi dans Pronote.
pub fn qr_login(qr: &Value, pin: &str, uuid: &str) -> Result<(Session, String, String, String)> {
    let key = md5(pin.as_bytes());
    let invalid = "Ce QR code n’est pas un QR code de connexion Pronote.";
    let field = |k: &str| -> Result<String> {
        let raw = hex::decode(qr[k].as_str().ok_or(invalid)?).map_err(|_| invalid.to_owned())?;
        let plain = aes_decrypt(&key, &[0; 16], &raw).map_err(|_| "Code à 4 chiffres incorrect pour ce QR code.".to_owned())?;
        String::from_utf8(plain).map_err(|_| "Code à 4 chiffres incorrect pour ce QR code.".to_owned())
    };
    let (login, jeton) = (field("login")?, field("jeton")?);
    let url = mobile_url(qr["url"].as_str().ok_or("Ce QR code ne contient pas d’adresse Pronote.")?)?;
    let mut s = Session::open(&url, true)?;
    let token = s.login(&login, &jeton, Mode::QrCode, uuid, None)?.ok_or("Pronote n’a pas délivré de jeton de connexion.")?;
    Ok((s, url, login, token))
}

/// Connexion avec un jeton déjà obtenu ; renvoie le nouveau jeton.
pub fn token_login(url: &str, login: &str, token: &str, uuid: &str, pin: Option<&str>) -> Result<(Session, String)> {
    let mut s = Session::open(url, true)?;
    let next = s.login(login, token, Mode::Token, uuid, pin)?.unwrap_or_else(|| token.to_owned());
    Ok((s, next))
}

/// Identifiant et mot de passe, échangés tout de suite contre un jeton : le mot de passe n'est pas gardé.
pub fn password_login(url: &str, username: &str, password: &str, uuid: &str, pin: Option<&str>) -> Result<(Session, String, String, String)> {
    let mut first = Session::open(url, false)?;
    first.login(username, password, Mode::Normal, uuid, pin)?;
    let code = format!("{:04}", rand::random::<u16>() % 10000);
    let qr = first.request_qr(&code)?;
    qr_login(&qr, &code, uuid)
}

// ---------- Conversions ----------

fn datetime(s: &str) -> Option<chrono::NaiveDateTime> {
    chrono::NaiveDateTime::parse_from_str(s, "%d/%m/%Y %H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(s, "%d/%m/%y %Hh%M"))
        .ok()
        .or_else(|| date(s).and_then(|d| d.and_hms_opt(0, 0, 0)))
}

fn date(s: &str) -> Option<chrono::NaiveDate> {
    let head = s.split(' ').next()?;
    chrono::NaiveDate::parse_from_str(head, "%d/%m/%Y")
        .or_else(|_| chrono::NaiveDate::parse_from_str(head, "%d/%m/%y"))
        .ok()
}

fn grade(s: &str) -> String {
    const LABELS: [&str; 8] = ["Absent", "Dispensé", "Non noté", "Inapte", "Non rendu", "Absent (0)", "Non rendu (0)", "Félicitations"];
    match s.strip_prefix('|').and_then(|n| n.parse::<usize>().ok()) {
        Some(n) if (1..=8).contains(&n) => LABELS[n - 1].to_owned(),
        _ => s.to_owned(),
    }
}

pub fn plain(html: &str) -> String {
    html2text::from_read(html.as_bytes(), 10_000).map(|t| t.trim().to_owned()).unwrap_or_default()
}

#[cfg(test)]
#[path = "pronote_tests.rs"]
mod tests;
