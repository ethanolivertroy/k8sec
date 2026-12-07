# KCSA security question review

Reviewed 2026-11-28 against current primary documentation from Kubernetes and the relevant tool, framework, and platform owners.

The review covers all 310 live questions and all 64 existing candidates, including answer choices and explanations. Live records also received a review of their supporting diagrams, YAML, and takeaways. Twenty further documentation-based scenarios were added and checked, bringing the separate candidate bank to 84 questions.

Applied corrections affect 271 live records. Of these, 144 include changes to a question, answer choice, answer index, question type, or explanation; the remainder change supporting material only. Three existing candidates were clarified: missing permission versus an RBAC deny, wildcard API-group scope, and the Pod configuration requesting privileged execution.

The candidate bank remains free of source and provenance fields. Evidence is kept in these separate review artifacts:

- [Live IDs 1–134](kcsa-audit-001-134.md), with [coverage and field replacements](kcsa-audit-001-134.json).
- [Live IDs 135–254](kcsa-audit-135-254.md), with [coverage and field replacements](kcsa-audit-135-254.json).
- [Live IDs 255–310](kcsa-audit-255-310.md), with [coverage and field replacements](kcsa-audit-255-310.json).
- [All 84 candidates](kcsa-audit-candidates.md), with [per-question coverage](kcsa-audit-candidates.json).

The app's 310 live questions also carry 820 named primary citations in their `sources` arrays, using the per-question evidence above. They appear under **Official References** in the YAML Diff/deep-dive view. The links cite Kubernetes documentation, official tool repositories and manuals, and framework or government publishers. Older secondary links were replaced with reviewed primary references. All citations are retained in the guarded generator overrides. The separate candidate bank remains unchanged by this citation update.

Reference retrieval checked 109 distinct review URLs: 106 returned HTTP 200 directly. Red Hat and HHS material was additionally retrieved through web indexing; the blocked Red Hat PDF link was replaced with its official HTML chapter. The NSA/CISA PDF and FedRAMP scope page were corroborated in official indexed results. Some official sites restrict automated retrieval; this is not a guarantee that every link will remain reachable or unchanged.

## Significant corrections

- Update obsolete AppArmor configuration and the PodSecurityPolicy deprecation/removal timeline. Distinguish Pod-level and container-level security context fields. See [Kubernetes security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) and [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/).
- Correct authorization, ServiceAccount token, admission ordering, audit-policy, and network-policy semantics. Avoid presenting namespacing, image signing, encryption, or a benchmark assessment as a complete security guarantee. See [RBAC](https://kubernetes.io/docs/reference/access-authn-authz/rbac/), [ServiceAccounts](https://kubernetes.io/docs/concepts/security/service-accounts/), and [NetworkPolicy](https://kubernetes.io/docs/concepts/services-networking/network-policies/).
- Correct NIST CSF 2.0 to six Functions, including Govern. See the [NIST release](https://www.nist.gov/news-events/news/2024/02/nist-releases-version-20-landmark-cybersecurity-framework).
- Distinguish image remediation from deleting a controller-managed Pod, container writable-layer lifetime from volume lifetime, API-server readiness from whole-cluster health, and integrity checks from publisher authenticity. Relevant primary references are linked per question in the audit files.

## Regeneration and validation

The corrected live bank is stored in `shared/datasets/kcsa/questions.json`. Reviewed replacements are persisted in `question-corrections.json`; the build script applies them only when the original question and source ID match. A mismatch stops regeneration before writing output.

Validation completed:

- Complete per-ID evidence coverage for all 310 live records and all 84 candidates, with no unresolved entries in this source-based pass.
- Valid answer indices, nonempty correct-answer lists, consistent single-choice cardinality, and unique candidate IDs and prompts.
- Candidate-bank metadata check confirms no provenance, source, reference URL, method, or research-date fields were reintroduced.
- Regeneration reproduces all 310 corrected live records exactly.
- A deliberately mismatched source identity is rejected before output is written.
- All 177 secure snippets recognized as YAML-style configuration parse successfully.
- `cargo test -p kcsa-workbench` passes, including rendering every live question and Atlas Mermaid diagram in both themes and resolving question/comic mappings.
- The reference-coverage regression test first failed on the uncited first question, then passed after citations were added. It requires a nonempty reference list, named HTTPS links, and inclusion of every link in the question's deep-dive Markdown.

## Limits

This is a documentation-based accuracy review, not certification that every configuration is secure for every environment. Current documentation can describe features newer than an exam's chosen Kubernetes version; version-dependent features require their stated prerequisites. Some inaccessible primary pages were corroborated through accessible first-party material or indexed extracts, as noted in the detailed reports. Legacy source links were not exhaustively checked.

YAML parsing and diagram rendering validate syntax and app compatibility. They do not establish Kubernetes API admission validity, policy effectiveness, or runtime behavior. No production cluster was changed, and the Kubernetes, Falco, Kyverno, cloud-provider, and other integration examples were not exercised against live installations. Illustrative keys, image references, and snippets must be adapted to an actual deployment.
