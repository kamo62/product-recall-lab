use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Debug)]
struct Scenario {
    suspect_roots: BTreeSet<String>,
    clean_roots: BTreeSet<String>,
    transforms: Vec<(String, Vec<String>)>,
    shipments: Vec<(String, String, bool)>,
    returns: Vec<(String, u32)>,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    shipments: Vec<(String, String, String)>,
    returned: Vec<(String, u32, String)>,
}

fn parse_case(input: &str) -> Result<Scenario, String> {
    let mut scenario = Scenario {
        suspect_roots: BTreeSet::new(),
        clean_roots: BTreeSet::new(),
        transforms: Vec::new(),
        shipments: Vec::new(),
        returns: Vec::new(),
    };
    for (line_no, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let invalid = || format!("line {}: invalid record", line_no + 1);
        match fields.as_slice() {
            ["root", "suspect", epc] => {
                scenario.suspect_roots.insert((*epc).to_string());
            }
            ["root", "clean", epc] => {
                scenario.clean_roots.insert((*epc).to_string());
            }
            ["transform", input, outputs @ ..] if !outputs.is_empty() => {
                scenario.transforms.push((
                    (*input).to_string(),
                    outputs.iter().map(|value| (*value).to_string()).collect(),
                ));
            }
            ["shipment", id, epc, "linked"] => {
                scenario
                    .shipments
                    .push(((*id).to_string(), (*epc).to_string(), true))
            }
            ["shipment", id, epc, "missing"] => {
                scenario
                    .shipments
                    .push(((*id).to_string(), (*epc).to_string(), false))
            }
            ["return", epc, quantity] => scenario.returns.push((
                (*epc).to_string(),
                quantity.parse::<u32>().map_err(|_| invalid())?,
            )),
            _ => return Err(invalid()),
        }
    }
    if scenario.suspect_roots.is_empty() || scenario.shipments.is_empty() {
        return Err("case requires a suspect root and at least one shipment".to_string());
    }
    Ok(scenario)
}

fn descendants(roots: &BTreeSet<String>, transforms: &[(String, Vec<String>)]) -> BTreeSet<String> {
    let mut trace = roots.clone();
    loop {
        let mut changed = false;
        for (input, outputs) in transforms {
            if trace.contains(input) {
                for output in outputs {
                    changed |= trace.insert(output.clone());
                }
            }
        }
        if !changed {
            return trace;
        }
    }
}

fn known_genealogy(scenario: &Scenario) -> BTreeSet<String> {
    let mut known = scenario
        .suspect_roots
        .union(&scenario.clean_roots)
        .cloned()
        .collect::<BTreeSet<_>>();
    for (input, outputs) in &scenario.transforms {
        known.insert(input.clone());
        known.extend(outputs.iter().cloned());
    }
    known
}

fn evaluate(scenario: &Scenario) -> Outcome {
    let suspect = descendants(&scenario.suspect_roots, &scenario.transforms);
    let known = known_genealogy(scenario);
    let shipments = scenario
        .shipments
        .iter()
        .map(|(id, epc, link_present)| {
            let status = if suspect.contains(epc) {
                "confirmed"
            } else if *link_present && known.contains(epc) {
                "excluded"
            } else {
                "unresolved"
            };
            (id.clone(), epc.clone(), status.to_string())
        })
        .collect();
    let returned = scenario
        .returns
        .iter()
        .map(|(epc, quantity)| {
            let status = if suspect.contains(epc) {
                "confirmed"
            } else {
                "unresolved"
            };
            (epc.clone(), *quantity, status.to_string())
        })
        .collect();
    Outcome {
        shipments,
        returned,
    }
}

fn render(outcome: &Outcome) -> String {
    let mut result = String::from("Shipment decisions:\n");
    for (shipment, epc, status) in &outcome.shipments {
        result.push_str(&format!("  {shipment} {epc} {status}\n"));
    }
    result.push_str("Returned stock:\n");
    for (epc, quantity, status) in &outcome.returned {
        result.push_str(&format!("  {epc} {quantity} {status}\n"));
    }
    result
}

fn run(path: &Path) -> Result<String, String> {
    let input = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let scenario = parse_case(&input)?;
    Ok(render(&evaluate(&scenario)))
}

fn main() {
    let fixture = env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/case.tsv".to_string());
    match run(Path::new(&fixture)) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("product-recall-lab: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/case.tsv");
        fs::read_to_string(path).expect("checked-in case fixture")
    }

    #[test]
    fn split_trace_produces_confirmed_excluded_and_unresolved_shipments() {
        let scenario = parse_case(&fixture()).unwrap();
        let outcome = evaluate(&scenario);
        assert_eq!(
            outcome.shipments,
            vec![
                (
                    "SHIP-001".to_string(),
                    "urn:epc:id:sgtin:0614141.107346.2001".to_string(),
                    "confirmed".to_string()
                ),
                (
                    "SHIP-002".to_string(),
                    "urn:epc:id:sgtin:0614141.107346.2003".to_string(),
                    "excluded".to_string()
                ),
                (
                    "SHIP-003".to_string(),
                    "urn:epc:id:sgtin:0614141.107346.2999".to_string(),
                    "unresolved".to_string()
                ),
            ]
        );
        assert_eq!(
            outcome.returned,
            vec![(
                "urn:epc:id:sgtin:0614141.107346.2002".to_string(),
                1,
                "confirmed".to_string()
            )]
        );
    }

    #[test]
    fn a_missing_link_to_known_clean_genealogy_stays_unresolved() {
        let input = fixture().replace(
            "SHIP-002 urn:epc:id:sgtin:0614141.107346.2003 linked",
            "SHIP-002 urn:epc:id:sgtin:0614141.107346.2003 missing",
        );
        let scenario = parse_case(&input).unwrap();
        assert_eq!(evaluate(&scenario).shipments[1].2, "unresolved");
    }

    #[test]
    fn cli_output_matches_checked_in_expected_output() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let actual = run(&base.join("fixtures/case.tsv")).unwrap();
        let expected = fs::read_to_string(base.join("fixtures/expected.txt")).unwrap();
        assert_eq!(actual, expected);
    }
}
