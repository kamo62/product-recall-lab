# Vendor contract and fixture boundary

## Contract coverage

The sample uses the GS1 [EPCIS and CBV 2.0.1 artefacts](https://ref.gs1.org/standards/epcis/2.0.1/artefacts) and the [EPCIS 2.0.1 standard](https://ref.gs1.org/standards/epcis/2.0.1/). It shows the JSON-LD EPCISDocument envelope, epcisBody.eventList, TransformationEvent inputEPCList/outputEPCList, ObjectEvent epcList/action, eventTime/eventTimeZoneOffset, bizStep, and disposition. The split follows the standard's input-to-output transformation relationship.

## Exact documented versus illustrative

EPCIS event types and field names, the standard JSON-LD context, and CBV business-step/disposition identifiers are standard-shaped. The EPC URNs, event records, times, lot relationships, and case outcomes are synthetic.

The starter namespace field starter:traceLinkStatus is an illustrative JSON-LD extension. It is not a GS1 EPCIS or CBV field. The value missing is a teaching annotation that makes an absent shipment genealogy link visible. A production implementation must determine unresolved status from the completeness and quality of the actual event graph, not rely on this extension.

The offline CLI reads `fixtures/case.tsv`, a compact lab contract. Its return of one unit corresponds to the one serialised EPC in the receiving event. The JSON-LD sample was checked independently against the official [EPCIS 2.0.1 JSON Schema](https://ref.gs1.org/standards/epcis/2.0.1/epcis-json-schema.json). That schema is an external reference. The starter test exercises the local file contract.

## Offline query adapter

A later adapter can read stored EPCIS query responses for GET `/queries/{queryName}/events`. Expect an EPCISQueryDocument and read `epcisBody.queryResults.resultsBody.eventList`. Preserve the query name, response time and each page's continuation link alongside the raw file. Accept the current EPCISDocument fixture as a second file input by reading `epcisBody.eventList`. Keep each event’s original reference for the recall evidence. If a page is missing or one event ID has conflicting contents, classify affected shipments as unresolved. [EPCIS 2.0.1 REST OpenAPI](https://ref.gs1.org/standards/epcis/2.0.1/openapi.json)
