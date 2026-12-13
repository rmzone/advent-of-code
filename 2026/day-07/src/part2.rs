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
    // need to work backwards
    // X -> no entry
    // double ops
    // Missing X
    // FRJKTS is -112,-25 from X (29)
    // FRJKTS is -112,-25 from JCKFKF
    // missing BB
    // JCKFKF is between BB and SDGDFD
    // BTPGVF is between SDGDFD and BB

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

    // this can have doubles
    /*let ins = match instructions.iter().find(|&u| u.id == id) {
        Some(ins) => ins,
        None => {
            // there is no ins for X so work backwards

            let last = last.unwrap();
            let id_to_find = instructions
                .iter()
                .find(|ins| {
                    ins.location == last.1.location && ins.id != id
                })
                .unwrap().id;
            info!(?id_to_find);
            &instructions.iter().find(|&u| u.id == id_to_find).unwrap()
        }
    };*/
    let &ins = &instructions.get(id).unwrap_or_else(|| panic!("unknown instruction {}", id));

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
