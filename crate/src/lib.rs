#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod common;
#[cfg(test)]
mod probe;
mod corner_brace;
mod desk_clamp;
mod din_rail;
mod double_pipe_clamp;
mod hardware;
mod hinge_bracket;
mod host;
mod l_bracket;
mod pipe_clamp;
mod shelf_bracket;
mod t_plate;
mod u_saddle;
mod z_offset;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::{forms, storage};
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::corner_brace;
    use crate::desk_clamp;
    use crate::din_rail;
    use crate::double_pipe_clamp;
    use crate::hinge_bracket;
    use crate::host;
    use crate::l_bracket;
    use crate::pipe_clamp;
    use crate::shelf_bracket;
    use crate::t_plate;
    use crate::u_saddle;
    use crate::z_offset;

    /// The host's commands, with a free name for every new named body.
    mod commands {
        use std::cell::RefCell;

        use super::craft::plugin::commands;
        use super::{PluginError, Value, json};
        use crate::host;

        thread_local! {
            /// This run's last `inspect.measure` reply: the names the design has.
            static MEASURED: RefCell<Option<String>> = const { RefCell::new(None) };
        }

        /// Forgets the last run's design.
        pub fn start() {
            MEASURED.set(None);
        }

        pub fn run(command: &str, args: &str) -> Result<String, PluginError> {
            if command == "inspect.measure" {
                let reply = commands::run(command, args)?;
                MEASURED.set(Some(reply.clone()));
                return Ok(reply);
            }
            if !args.contains("\"body_name\"") {
                return commands::run(command, args);
            }
            let mut call: Value = super::parse(args)?;
            if MEASURED.with_borrow(Option::is_none) {
                run("inspect.measure", "{}")?;
            }
            if let Some(wanted) = call["body_name"].as_str() {
                let name = MEASURED.with_borrow(|reply| {
                    host::free_name(wanted, reply.as_deref().unwrap_or_default())
                });
                call["body_name"] = json!(name);
            }
            commands::run(command, &call.to_string())
        }
    }

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            let result = match entry.as_str() {
                "l-bracket" => run_l(&params),
                "u-saddle" => run_u(&params),
                "z-offset" => run_z(&params),
                "din-rail" => run_din(&params),
                "corner-brace" => run_corner(&params),
                "t-plate" => run_t_plate(&params),
                "shelf-bracket" => run_shelf(&params),
                "desk-clamp" => run_desk_clamp(&params),
                "pipe-clamp" => run_pipe_clamp(&params),
                "double-pipe-clamp" => run_double_pipe_clamp(&params),
                "hinge-bracket" => run_hinge_bracket(&params),
                "edit-last" => run_edit_last(),
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() && entry != "edit-last" {
                let _ = commands::run("view.fit", "{}");
                let saved = json!({ "entry": entry, "params": params });
                let _ = storage::put_blob("last_run.json", saved.to_string().as_bytes(), false, false);
            }
            result.map_err(|e| name_field(&entry, e))
        }
    }

    fn run_steps(steps: &[Step], fallback: &str) -> Result<String, PluginError> {
        let mut body = fallback.to_string();
        let mut sketch = Value::Null;
        for step in steps {
            let mut call = step.params.clone();
            if !step.creates && !step.uses_sketch && step.command.starts_with("solid.") {
                call["targets"] = json!([body]);
            }
            if step.uses_sketch {
                if call.get("sketch").is_some_and(Value::is_null) || step.command.starts_with("sketch.") {
                    call["sketch"] = sketch.clone();
                }
                if step.command == "solid.extrude" {
                    call["targets"] = json!([body]);
                }
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.creates {
                body = created(&reply, fallback);
            }
            if step.command == "sketch.create" {
                sketch = parse(&reply)?.get("sketch").cloned().unwrap_or(Value::Null);
            }
        }
        Ok(body)
    }

    fn run_l(params: &Value) -> Result<String, PluginError> {
        let r = l_bracket::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&l_bracket::steps(&r, origin), l_bracket::BODY)?;
        Ok(l_bracket::reply(&r, &body).to_string())
    }

    fn run_u(params: &Value) -> Result<String, PluginError> {
        let r = u_saddle::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&u_saddle::steps(&r, origin), u_saddle::BODY)?;
        Ok(u_saddle::reply(&r, &body).to_string())
    }

    fn run_z(params: &Value) -> Result<String, PluginError> {
        let r = z_offset::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&z_offset::steps(&r, origin), z_offset::BODY)?;
        Ok(z_offset::reply(&r, &body).to_string())
    }

    fn run_din(params: &Value) -> Result<String, PluginError> {
        let r = din_rail::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&din_rail::steps(&r, origin), din_rail::BODY)?;
        Ok(din_rail::reply(&r, &body).to_string())
    }

    fn run_corner(params: &Value) -> Result<String, PluginError> {
        let r = corner_brace::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&corner_brace::steps(&r, origin), corner_brace::BODY)?;
        Ok(corner_brace::reply(&r, &body).to_string())
    }

    fn run_t_plate(params: &Value) -> Result<String, PluginError> {
        let r = t_plate::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&t_plate::steps(&r, origin), t_plate::BODY)?;
        Ok(t_plate::reply(&r, &body).to_string())
    }

    fn run_shelf(params: &Value) -> Result<String, PluginError> {
        let r = shelf_bracket::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&shelf_bracket::steps(&r, origin), shelf_bracket::BODY)?;
        Ok(shelf_bracket::reply(&r, &body).to_string())
    }

    fn run_desk_clamp(params: &Value) -> Result<String, PluginError> {
        let r = desk_clamp::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let body = run_steps(&desk_clamp::steps(&r, origin), desk_clamp::BODY)?;
        Ok(desk_clamp::reply(&r, &body).to_string())
    }

    fn run_pipe_clamp(params: &Value) -> Result<String, PluginError> {
        let r = pipe_clamp::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let [base, cap] = pipe_clamp::steps(&r, origin);
        let bodies = [
            run_steps(&base, pipe_clamp::BASE)?,
            run_steps(&cap, pipe_clamp::CAP)?,
        ];
        Ok(pipe_clamp::reply(&r, &bodies).to_string())
    }

    fn run_double_pipe_clamp(params: &Value) -> Result<String, PluginError> {
        let r = double_pipe_clamp::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = double_pipe_clamp::steps(&r, origin)
            .iter()
            .map(|(name, steps)| run_steps(steps, name))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(double_pipe_clamp::reply(&r, &bodies).to_string())
    }

    fn run_hinge_bracket(params: &Value) -> Result<String, PluginError> {
        let r = hinge_bracket::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let ([a, b], turn) = hinge_bracket::steps(&r, origin);
        let bodies = [
            run_steps(&a, hinge_bracket::LEG_A)?,
            run_steps(&b, hinge_bracket::LEG_B)?,
        ];
        if let Some(mut call) = turn {
            call["bodies"] = json!([bodies[1]]);
            commands::run("solid.move", &call.to_string())?;
        }
        Ok(hinge_bracket::reply(&r, &bodies).to_string())
    }

    fn run_edit_last() -> Result<String, PluginError> {
        let Ok(bytes) = storage::get_blob(None, "last_run.json", 0, 1_048_576) else {
            return Err(invalid(
                "edit-last",
                "no previous bracket found in this design yet: create a bracket first",
            ));
        };
        if bytes.is_empty() {
            return Err(invalid(
                "edit-last",
                "no previous bracket found in this design yet: create a bracket first",
            ));
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| invalid("edit-last", format!("invalid stored UTF-8: {e}")))?;
        let saved: Value = serde_json::from_str(&text)
            .map_err(|e| invalid("edit-last", format!("invalid stored JSON: {e}")))?;
        let entry = saved
            .get("entry")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("edit-last", "stored run has no entry name"))?;
        let params = saved.get("params").cloned().unwrap_or_else(|| json!({}));
        match forms::open(entry, &params.to_string()) {
            Ok(()) => Ok(json!({"opened": true, "entry": entry, "params": params}).to_string()),
            Err(_) => Ok(json!({
                "opened": false,
                "entry": entry,
                "params": params,
                "note": "Run Edit Last Part interactively in SolidCraft to reopen the pre-filled dialog."
            })
            .to_string()),
        }
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    /// The error with its field's dialog title in the text.
    fn name_field(entry: &str, error: PluginError) -> PluginError {
        match error {
            PluginError::InvalidInput(FieldFailure { field, reason }) => {
                let reason = host::explain(entry, &field, &reason);
                PluginError::InvalidInput(FieldFailure { field, reason })
            }
            other => other,
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
