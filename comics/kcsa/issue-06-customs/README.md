# 6 · The Great Rubber Stampede

**Customs** · Compliance and Security Frameworks · 10% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

The gremlin wants a single stamp that certifies everything. Kube-Kat would like to see the receipts first.

![Kube-Kat rides a wave of ducks carrying rubber stamps through customs. Sora unrolls receipts.](pages/page-01.jpg)

![The gremlin wants a single stamp to certify everything. Which requirements were in scope? Where is the evidence? One paw print proves they have a cat.](pages/page-02.jpg)

![Picture six jobs for NIST CSF 2.0. Govern at the wheel, Identify what is at risk, Protect with the lock, Detect with the alarm, Respond with a rescue cart and Recover by restarting the belt.](pages/page-03.jpg)

![A CIS Benchmark gives configuration guidance. Check the right version and scope, and review manual items. The gremlin wants to be crowned king of compliance. The ducks also have crowns.](pages/page-04.jpg)

![STRIDE charades begin with a duck pretending to be a cat for Spoofing. A changed ticket represents Tampering. Bao denies stamping a receipt for Repudiation. Is there proof?](pages/page-05.jpg)

![Private letters unroll for Information disclosure. Ducks jam the belt for Denial of service. An elevator lifts Bao with a master key for Elevation of privilege. “I only wanted the bathroom.”](pages/page-06.jpg)

![The SBOM lists components. Build provenance describes how the sandwich was made. Verify the signature and the expected signer. The duck is actually the chef.](pages/page-07.jpg)

![Automate repeatable checks. Save the rule, result, scope and time. Distinguish reporting a violation from blocking a change. Bao’s sandwich passed because the tool scanned the plate.](pages/page-08.jpg)

![Bags, tower, gate, lost and found, kitchen, customs. The whole crew sprints for Flight 43 with three mustachioed bags in pursuit.](pages/page-09.jpg)

![Bao gets a window seat inside the plane at last. Before landing, recall one lesson at each of the six stops. The flight attendant asks, “Dumpling?” Bao holds up a ticket. “Passenger!”](pages/page-10.jpg)

## Field notes

### Check the scope

**6.1 · Steer the wheel**

NIST Cybersecurity Framework (CSF) 2.0 organizes outcomes. Govern sets risk strategy and oversight. Identify the risks. Protect with safeguards. Detect events. Respond to incidents. Recover operations. These functions work together. [NIST CSF 2.0](https://www.nist.gov/publications/nist-cybersecurity-framework-csf-20) · [CSF functions](https://csrc.nist.gov/glossary/term/csf_function) · [NIST CSF questions](https://www.nist.gov/cyberframework/faqs)

**6.1 · Choose the right desk**

ISO/IEC 27001 sets requirements for an information security management system. PCI DSS focuses on payment account data. A CIS Kubernetes Benchmark recommends settings. Ask which requirements, assets and environments are in scope. [ISO/IEC 27001](https://www.iso.org/standard/27001) · [PCI DSS](https://www.pcisecuritystandards.org/standards/pci-dss/) · [CIS Kubernetes Benchmarks](https://www.cisecurity.org/benchmark/kubernetes)

**6.4 · Check before stamping**

kube-bench checks configurations against CIS Kubernetes Benchmark tests. Select the applicable platform and version. Review manual checks. Record time, scope, result and exceptions. A passing run covers only what it checked. [CIS Kubernetes Benchmarks](https://www.cisecurity.org/benchmark/kubernetes) · [kube-bench](https://github.com/aquasecurity/kube-bench) · [kube-bench test types](https://aquasecurity.github.io/kube-bench/latest/flags-and-commands/)

### Play threat charades

**6.2 · S · T · R**

Spoofing uses a false identity. Check credentials. Tampering changes something without permission. Verify integrity. Repudiation puts a disputed action in doubt. Protect records of who did what and when. [Microsoft STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats) · [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) · [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/)

**6.2 · I · D · E**

Information disclosure leaks data. Limit access and encrypt it. Denial of service harms availability. Budget resources. Elevation of privilege grants more power than intended. Apply least privilege and review indirect rights. [Microsoft STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats) · [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/) · [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) · [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/)

**6.2 · From model to test**

Apply STRIDE to the data flows and trust boundaries you drew at Lost and Found. Choose controls and test them. MITRE ATT&CK for Containers catalogs observed adversary behaviors to help review defensive coverage. [Microsoft data flow diagrams](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-getting-started) · [Microsoft STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats) · [MITRE ATT&CK for containers](https://attack.mitre.org/matrices/enterprise/containers/)

### Follow the receipts

**6.3 · The ingredient list**

A software bill of materials (SBOM) inventories components and relationships. SPDX and CycloneDX can express this inventory. Tie it to a release. When a vulnerability appears, compare affected versions and assess impact. [SPDX specifications](https://spdx.dev/use/specifications/) · [CycloneDX software inventory](https://cyclonedx.org/capabilities/sbom/) · [Amazon ECR scanning](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-scanning.html)

**6.3 · The kitchen record**

Supply-chain Levels for Software Artifacts (SLSA) v1.2 has a Build track. L1 has provenance. L2 adds signed provenance from a hosted build platform. L3 adds stronger isolation and protection against forgery. Verify the evidence. [SLSA 1.2 Build track](https://slsa.dev/spec/v1.2/build-track-basics) · [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance) · [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/) · [SLSA 1.2 specification](https://slsa.dev/spec/v1.2/)

**6.4 · Report, block or alert?**

Gatekeeper audit can report existing policy violations. Admission enforcement can reject new noncompliant writes. A runtime tool such as Falco can alert on unexpected behavior after launch. Recheck after fixes and save evidence. [Gatekeeper audit](https://open-policy-agent.github.io/gatekeeper/website/docs/audit/) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/) · [Falco runtime security](https://falco.org/docs/)

### Read the fine print

**6.1 · Travel records or health records?**

The EU’s GDPR governs personal data processing within its scope. The US HIPAA Security Rule sets safeguards for electronic protected health information at covered entities and business associates. Check the data and the organization. [EU personal data](https://commission.europa.eu/law/law-topic/data-protection/data-protection-explained_en) · [HIPAA Security Rule](https://www.hhs.gov/hipaa/for-professionals/security/laws-regulations/index.html)

**6.3 · Who was allowed in the kitchen?**

In classic in-toto, a signed layout describes the expected steps and who may perform them. Signed link metadata records what happened at each step. Compare the links with the layout. The ingredient list alone cannot do this. [in-toto layout and links](https://in-toto.io/docs/getting-started/) · [CycloneDX software inventory](https://cyclonedx.org/capabilities/sbom/)

**6.4 · Before, during and after**

KubeLinter checks manifests and Helm charts before deployment. An admission policy can reject an API change. kube-bench checks cluster configuration against a benchmark. Falco watches runtime behavior. Save evidence from each stage. [KubeLinter](https://github.com/stackrox/kube-linter) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/) · [kube-bench](https://github.com/aquasecurity/kube-bench) · [Falco runtime security](https://falco.org/docs/)

### Case file · The stamp audit

What can we actually claim from two fictional inspection slips? Look for missing evidence.

*Excerpts for comparison.*

**The benchmark slip**

```text
scope     worker pool A
result    automated checks passed
pending   two manual checks
```

Only the tested portion of pool A passed. Identify the benchmark version, record when it ran and complete the remaining checks. [kube-bench test types](https://aquasecurity.github.io/kube-bench/latest/flags-and-commands/) · [CIS Kubernetes Benchmarks](https://www.cisecurity.org/benchmark/kubernetes)

**The inventory slip**

```text
release   lunch-43
SBOM      cheese v2, bread v3
builder   unknown
```

The list says which ingredients were reported. Verify the release digest and build provenance before trusting a claim about the builder. [CycloneDX software inventory](https://cyclonedx.org/capabilities/sbom/) · [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance) · [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/)

## Memory walk

![Receipts · Checklist · Duck in disguise · Paw stamp · Elevator and master key](pages/postcard.jpg)

Ride a stamp through customs. Steer the wheel, check the luggage, turn the lock, hear the alarm, drive the rescue cart and restart the belt. Now walk the airport backwards.

1. Name the six NIST CSF 2.0 functions from the wheel to the belt.
2. Name the six STRIDE threats from the duck disguise to Bao’s master key.
3. What three questions do an SBOM, provenance and a verified signature answer?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “The audit confirmed we have a cat.”

1. Govern, Identify, Protect, Detect, Respond, Recover. Think of these as concurrent responsibilities.
2. Spoofing, Tampering, Repudiation, Information disclosure, Denial of service, Elevation of privilege.
3. Which components? How was it built? Which trusted key or identity signed this artifact? Check that all three refer to the same release.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. An organization wants an information security management system standard. Which document fits?**

- **A** CIS Kubernetes Benchmark
- **B** ISO/IEC 27001
- **C** CycloneDX

<details><summary>Check your answer</summary>

**B · ISO/IEC 27001**

ISO/IEC 27001 defines requirements for an information security management system. The benchmark gives configuration guidance. [ISO/IEC 27001](https://www.iso.org/standard/27001)

</details>

**2. All legitimate orders stall because the baggage belt is flooded. Which STRIDE threat describes the loss of availability?**

- **A** Denial of service
- **B** Repudiation
- **C** Spoofing

<details><summary>Check your answer</summary>

**A · Denial of service**

Denial of service prevents intended use. The flood might be accidental or malicious. Investigate the cause separately. [Microsoft STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)

</details>

**3. A release already has an SBOM. What additional question is specifically addressed by build provenance?**

- **A** Which packages have known CVEs?
- **B** Who may push this release tag?
- **C** Which builder created this artifact?

<details><summary>Check your answer</summary>

**C · Which builder created this artifact?**

An SBOM inventories components. SLSA build provenance identifies the builder and describes the build. Verify it against the release. [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance)

</details>

**4. Which tool is intended to alert on suspicious runtime behavior such as an unexpected process?**

- **A** kube-bench
- **B** Cosign
- **C** Falco

<details><summary>Check your answer</summary>

**C · Falco**

Falco evaluates runtime events using rules. An alert still requires investigation and response. [Falco runtime security](https://falco.org/docs/)

</details>

**5. A matching cluster scan passed its automated checks. What is the soundest next action?**

- **A** Mark skipped manual tests as passed
- **B** Review scope, exceptions and manual items
- **C** Extend the result to all platform versions

<details><summary>Check your answer</summary>

**B · Review scope, exceptions and manual items**

Confirm which benchmark and checks actually applied. Manual checks and untested requirements need separate evidence. [kube-bench test types](https://aquasecurity.github.io/kube-bench/latest/flags-and-commands/)

</details>

**6. An operator wants a report of existing resources that violate Gatekeeper constraints. Which feature fits?**

- **A** Gatekeeper audit
- **B** API server request logging
- **C** Gatekeeper’s admission webhook alone

<details><summary>Check your answer</summary>

**A · Gatekeeper audit**

Gatekeeper audit checks existing resources. An admission rejection concerns an incoming request. Review the report and its coverage. [Gatekeeper audit](https://open-policy-agent.github.io/gatekeeper/website/docs/audit/)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 6.1 · Compliance Frameworks | [1](pages/page-01.jpg), [2](pages/page-02.jpg), [3](pages/page-03.jpg), [4](pages/page-04.jpg) | 41, 44 |
| 6.2 · Threat Modeling Frameworks | [5](pages/page-05.jpg), [6](pages/page-06.jpg) | 22 |
| 6.3 · Supply Chain Compliance | [7](pages/page-07.jpg) | 31 |
| 6.4 · Automation and Tooling | [4](pages/page-04.jpg), [8](pages/page-08.jpg) | 35 |

[Back to Flight 43](../README.md)
