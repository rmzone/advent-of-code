use std::collections::{BTreeMap, HashMap};
use glam::IVec2;
use common::custom_error::Result;
use tracing::info;
use crate::{parse_input, Instruction, Location};
use crate::Location::{IsAt, IsBetween, IsFrom};

pub fn process(input: &str) -> Result<String> {
    let (_, instructions) = parse_input(input)?;

    info!("{:?}", instructions);

    // this panics as there is no entry for X
    // looks like JCKFKF is an alias for X. ie duplicate instructions
    // but I get a stack overflow
    // Gaussian elimination is supposedly the solution?
    // see /2025/day-10/src/lib.rs

    let mut results = HashMap::new();
    let location = resolve_location("JCKFKF", &instructions, &mut results, None);

    Ok(format!("{},{}", location.x, location.y))
}

pub fn resolve_location<'a>(
    id: &'a str,
    instructions: &BTreeMap<&str, Instruction<'a>>, // can have multiple values :(
    results: &mut std::collections::HashMap<&'a str, glam::IVec2>,
    last: Option<(&'a str, &Instruction)>,
) -> IVec2 {
    if let Some(location) = results.get(id) {
        return *location;
    }

    let ins = match instructions.get(id) {
        Some(ins) => ins,
        None => {
            // todo: special case we start X has no last :(

            let (last_id,  last_ins) = last.unwrap_or_else(|| panic!("unknown instruction '{}'", id));
            let id_to_find = instructions
                .iter()
                .find(|(id_p, op)| {
                    op == &last_ins && id_p != &&id
                })
                .unwrap()
                .0;
            info!(?id_to_find);
            instructions.get(id_to_find).unwrap()
        }
    };

    let last = Some((id, ins));
    match ins.location {
        IsFrom(location, from) => {
            let from_location: IVec2;
            if let Some(ins_from) = results.get(from) {
                from_location = *ins_from;
            } else {
                from_location = resolve_location(from, instructions, results, last);
            }

            let new_from = location + from_location;
            results.insert(id, new_from);
            new_from
        }
        IsBetween(a, b) => {
            let a_location: IVec2;
            if let Some(ins_from) = results.get(a) {
                a_location = *ins_from;
            } else {
                a_location = resolve_location(a, instructions, results, last);
            }

            let b_location: IVec2;
            if let Some(ins_from) = results.get(b) {
                b_location = *ins_from;
            } else {
                b_location = resolve_location(b, instructions, results, last);
            }

            let new_loc = a_location + (b_location - a_location) / 2;
            results.insert(id, new_loc);
            new_loc
        }
        IsAt(location) => {
            results.insert(id, location);
            location
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "A is at 0,0
A is between SHOVEL and X
SHOVEL is 10,10 from X";
        assert_eq!("0,0", process(input)?);
        Ok(())
    }
}
