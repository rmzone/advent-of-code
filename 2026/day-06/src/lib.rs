use std::io::Write;
use nom::Parser;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, line_ending};
use nom::combinator::opt;
use nom::IResult;
use nom::multi::{fold_many0, separated_list1};
use nom::sequence::{separated_pair, terminated};

pub mod part1;
pub mod part2;

pub fn parse_input(input: &str) -> IResult<&str, BTreeMap<&str, BTreeSet<&str>>> {
    let (input, nodes) = separated_list1(line_ending, node).parse(input)?;
let mut map: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (id, connections) in nodes {
        for conn in connections {
            map.entry(id).or_default().insert(conn);
        }
    }

    Ok((input, map))
}

fn node(input: &str) -> IResult<&str, (&str, Vec<&str>)> {
    separated_pair(
        digit1,
        tag("-"),
        separated_list1(tag(","), digit1),
    ).parse(input)
}

pub fn generate_graph(nodes:BTreeMap<&str, BTreeSet<&str>>) {
    let mut graph = File::create("graph.viz").unwrap();
    writeln!(graph,
    r#"graph Grid {{
  1 [style=filled,fillcolor=red]
  2 [style=filled,fillcolor=green]
  3 [style=filled,fillcolor=blue]
  2026 [style=filled,fillcolor=magenta]"#).unwrap();

    for (id, conns) in &nodes {
        for conn in conns.iter() {
            writeln!(graph, "  {id} -- {conn}").unwrap();
        }
    }

    writeln!(graph, "}}").unwrap();
}
