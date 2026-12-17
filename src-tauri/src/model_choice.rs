use super::{Result, str_of};
use serde_json::{Value, json};
use std::process::Command;

pub fn scope(value: &str) -> Result<&str> {
    match value {
        "default" | "guide" | "math" | "writing" | "correction" | "profile" | "observe"
        | "recommend" | "review" => Ok(value),
        _ => Err("Tâche inconnue.".into()),
    }
}

fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.len() <= 120
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.:".contains(&c))
}

pub fn validate(name: &str, choice: &Value) -> Result<Value> {
    super::cli(name)?;
    let model = choice["model"].as_str().ok_or("Modèle invalide.")?.trim();
    let effort = choice["effort"].as_str().ok_or("Effort invalide.")?;
    if !model.is_empty() && !identifier(model) {
        return Err("Indiquez un identifiant de modèle valide.".into());
    }
    if !(matches!(effort, "" | "low" | "medium" | "high")
        || (name == "codex" && effort == "xhigh")
        || (name == "claude" && effort == "max"))
    {
        return Err("Niveau de raisonnement invalide.".into());
    }
    Ok(json!({"model":model,"effort":effort}))
}

pub fn resolved(routing: &Value, name: &str, task: &str) -> Result<Value> {
    let choices = &routing["models"][name];
    let mut choice = json!({});
    for key in ["model", "effort"] {
        let specific = str_of(&choices[scope(task)?], key);
        choice[key] = json!(if specific.is_empty() {
            str_of(&choices["default"], key)
        } else {
            specific
        });
    }
    validate(name, &choice)
}

pub fn apply(cmd: &mut Command, name: &str, choice: &Value) -> Result<()> {
    let value = validate(name, choice)?;
    let model = str_of(&value, "model");
    let effort = str_of(&value, "effort");
    if !model.is_empty() {
        cmd.arg("--model").arg(model);
    }
    if !effort.is_empty() {
        if name == "claude" {
            cmd.arg("--effort").arg(effort);
        } else {
            cmd.arg("-c")
                .arg(format!("model_reasoning_effort=\"{effort}\""));
        }
    }
    Ok(())
}

// Ne jamais déduire le modèle depuis le texte généré ni le réglage demandé.
pub fn reported(v: &Value) -> Option<String> {
    let name = v["model"].as_str().or_else(|| {
        let usage = v["modelUsage"].as_object()?;
        if usage.len() == 1 {
            usage.keys().next().map(String::as_str)
        } else {
            None
        }
    })?;
    identifier(name).then(|| name.to_owned())
}
