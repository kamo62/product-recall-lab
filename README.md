# Product Recall Lab

An 8–15 hour offline Rust starter for a compact traceability decision. It follows one suspect input through a split, classifies a confirmed shipment and a known clean shipment, leaves a shipment with missing lineage unresolved, and confirms returned stock.

## Run offline

    cargo test --offline --locked
    cargo run --offline --locked
    cargo run --offline --locked -- fixtures/case.tsv

The CLI reads the checked-in case. The project uses only the Rust standard library; it makes no network calls and needs no service or key.

## Case and contract

fixtures/case.tsv is the compact input to the CLI. fixtures/epcis_2_0_1_sample.json contains synthetic EPCIS 2.0.1 JSON-LD events for the same scenario. CONTRACT.md separates standard event fields from the one illustrative extension used to call out a missing trace link. fixtures/expected.txt records the CLI's expected decisions.

The sample includes one suspect transformation split, a clean control transformation, two linked shipments, one unresolved shipment whose source link is absent, and a receipt of returned stock. All EPC identifiers and event values are synthetic.

## Starter limits

The CLI consumes the compact TSV contract, not the JSON-LD document. The classifier handles instance EPC identifiers, simple input-to-output transformations, and an explicit link-completeness marker. It does not validate EPCIS schemas, class-level quantity events, aggregation, transformation IDs spanning events, event correction/deletion, or time ordering. See ROADMAP.md for the next steps.

## License

MIT. See LICENSE.
