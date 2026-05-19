import type { Evidence, GraphPayload, InvestigationCase, Relationship, Entity, TransformDefinition } from "@signalforge/shared";

export const sampleCase: InvestigationCase = {
  id: "case-shadow-harbor",
  title: "Shadow Harbor Leak",
  summary: "Seed case: leaked infrastructure, reused aliases, and suspicious hosting overlap.",
  status: "active",
  priority: "high",
  created_at: new Date().toISOString(),
  updated_at: new Date().toISOString()
};

export const sampleEntities: Entity[] = [
  entity("ent-person-ada", "Person", "Ada Cross", "Ada Cross", 0.81, ["subject", "identity"]),
  entity("ent-user-night", "Username", "nightforge", "nightforge", 0.88, ["alias", "pivot"]),
  entity("ent-email-proton", "Email", "nightforge@proton.me", "nightforge@proton.me", 0.76, ["contact"]),
  entity("ent-domain", "Domain", "blackquay.dev", "blackquay.dev", 0.91, ["infrastructure", "web"]),
  entity("ent-ip", "IP Address", "185.199.110.153", "185.199.110.153", 0.74, ["hosting"]),
  entity("ent-org", "Organization", "Black Quay Research", "Black Quay Research", 0.62, ["front"]),
  entity("ent-loc", "Location", "Reykjavik", "64.1466,-21.9426", 0.57, ["geo"]),
  entity("ent-wallet", "Cryptocurrency Wallet", "bc1q9x...forge", "bc1q9x4zk6k3signalforge", 0.69, ["funding"]),
  entity("ent-event", "Event", "Certificate renewed", "2026-04-21T08:22:00Z", 0.83, ["timeline", "ssl"])
];

export const sampleRelationships: Relationship[] = [
  rel("ent-person-ada", "ent-user-night", "uses", 2),
  rel("ent-user-night", "ent-email-proton", "registered", 1.4),
  rel("ent-email-proton", "ent-domain", "whois contact", 1.7),
  rel("ent-domain", "ent-ip", "resolves to", 1.2),
  rel("ent-org", "ent-domain", "operates", 1.5),
  rel("ent-domain", "ent-event", "observed event", 1),
  rel("ent-wallet", "ent-org", "funds", 0.9),
  rel("ent-loc", "ent-org", "claimed location", 0.7)
];

export const sampleEvidence: Evidence[] = [
  {
    id: "ev-seed-note",
    case_id: sampleCase.id,
    entity_id: "ent-domain",
    title: "Wayback capture summary",
    evidence_type: "web-archive",
    path: null,
    hash: "0f3284a3d71893ccab4e",
    metadata: { parser: "seed", mime: "text/plain" },
    extracted_text: "Archived landing page references nightforge and blackquay.dev CDN paths.",
    created_at: new Date().toISOString()
  }
];

export const sampleGraph: GraphPayload = {
  case_data: sampleCase,
  entities: sampleEntities,
  relationships: sampleRelationships,
  evidence: sampleEvidence
};

export const sampleTransforms: TransformDefinition[] = [
  { id: "local.dns.resolve", name: "Resolve DNS", description: "Local DNS-style enrichment", input_types: ["Domain", "Website"], risk: "local" },
  { id: "local.username.pivot", name: "Username Pivot", description: "Candidate account pivots", input_types: ["Username"], risk: "local" },
  { id: "local.email.breach-hints", name: "Email Breach Hints", description: "Offline email pivots", input_types: ["Email"], risk: "local" },
  { id: "local.infra.cert", name: "SSL Certificate Parse", description: "Certificate timeline extraction", input_types: ["Domain", "IP Address"], risk: "local" }
];

function entity(id: string, entity_type: Entity["entity_type"], label: string, value: string, confidence: number, tags: string[]): Entity {
  return {
    id,
    case_id: sampleCase.id,
    entity_type,
    label,
    value,
    confidence,
    tags,
    metadata: { seeded: true },
    notes: "Seeded analytic pivot for MVP validation.",
    source: "sample-dataset",
    created_at: new Date().toISOString(),
    updated_at: new Date().toISOString()
  };
}

function rel(source_id: string, target_id: string, label: string, weight: number): Relationship {
  return {
    id: `${source_id}-${target_id}`,
    case_id: sampleCase.id,
    source_id,
    target_id,
    label,
    weight,
    confidence: 0.76,
    source: "sample-dataset",
    metadata: { seeded: true },
    created_at: new Date().toISOString()
  };
}
