#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod common;
#[cfg(test)]
mod probe;
mod corner_brace;
mod desk_clamp;
mod din_rail;
mod hardware;
mod hinge_bracket;
mod l_bracket;
mod pipe_clamp;
mod shelf_bracket;
mod t_plate;
mod u_saddle;
mod z_offset;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::corner_brace;
    use crate::desk_clamp;
    use crate::din_rail;
    use crate::hinge_bracket;
    use crate::l_bracket;
    use crate::pipe_clamp;
    use crate::shelf_bracket;
    use crate::t_plate;
    use crate::u_saddle;
    use crate::z_offset;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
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
                "hinge-bracket" => run_hinge_bracket(&params),
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() {
                let _ = commands::run("view.fit", "{}");
            }
            result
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

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
