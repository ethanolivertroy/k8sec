# Flight 43 · Technical review

Reviewed 13 December 2026. Each issue’s **Field notes** section pairs its teaching points with sources. The **Coverage** tables map the story and mixed practice back to the numbered objectives. Each answer has a reference in the GitHub guide and the offline HTML reader. The ebook includes the reasoning and the short source name so it works without Wi-Fi.

## Why 43?

The [Linux Foundation certification page](https://training.linuxfoundation.org/certification/kubernetes-and-cloud-native-security-associate-kcsa/) lists 43 competencies. The [CNCF outline](https://github.com/cncf/curriculum/blob/main/kcsa/README.md) lists the same six domain weights but omits a separate authorization bullet. This series includes authorization at stop 3. The 50 mixed cases use 7, 11, 11, 8, 8 and 5 questions in domain order, with at least one per competency. That distribution is a practice design. The live exam can vary.

We used the supplied study pack to identify topics, confusable terms and examples worth testing. We checked the material selected for the book against primary guidance and wrote new situations, options and explanations. The private archive stays outside the repository. This review covers the published material. It does not evaluate every file in the study pack.

## Where the jokes stop

### [1 · Baggage claim](issue-01-four-cs/README.md#field-notes)

The [historical Kubernetes 4Cs model](https://raw.githubusercontent.com/kubernetes/website/release-1.27/content/en/docs/concepts/security/overview.md) and [current cloud native guidance](https://kubernetes.io/docs/concepts/security/cloud-native-security/) give complementary ways to organize controls. A moving tag explains why the pulled image can differ from an approved one. Sora still needs the fictional lab finding to identify the miner. The [incident review](issue-01-four-cs/fact-check.md) also distinguishes EC2 node credentials from EKS workload permissions and covers every case in the pilot.

### [2 · Control tower](issue-02-control-tower/README.md#field-notes)

The six objects pair with jobs. Follow them as a memory route. Controllers interact through the API. The [API server](https://kubernetes.io/docs/concepts/overview/components/) is the front end for Kubernetes API requests. The [ReplicaSet controller](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/) reconciles counts, the [scheduler](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/) chooses a node, and the kubelet calls the runtime through [CRI](https://kubernetes.io/docs/concepts/containers/cri/). CNI concerns networking and [CSI](https://kubernetes.io/docs/concepts/storage/volumes/#csi) concerns storage. Some network implementations replace kube-proxy. Check [policy enforcement](https://kubernetes.io/docs/concepts/services-networking/network-policies/) separately from Service reachability.

### [3 · Boarding gate](issue-03-boarding-gate/README.md#field-notes)

Apply the three checkpoints to a typical Pod create. Ordinary [read verbs skip admission](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/). [RoleBinding scope](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) still matters when the binding references a ClusterRole. The [three standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/) describe restrictions. The [three admission modes](https://kubernetes.io/docs/concepts/security/pod-security-admission/) determine what to do about violations. Enforce acts on the Pod. Warn and audit can check a workload template early. The network example assumes an enforcing implementation and ordinary Pod-to-Pod connections. The [peer selectors](https://kubernetes.io/docs/concepts/services-networking/network-policies/#behavior-of-to-and-from-selectors) illustrate intersection versus alternatives.

### [4 · Lost and found](issue-04-lost-found/README.md#field-notes)

A [controller](https://kubernetes.io/docs/concepts/architecture/controller/) recreating a Pod is consistent with healthy reconciliation. Inspect the owning object, trusted release and [audit history](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) before attributing an incident. The duck flood illustrates loss of availability regardless of intent. [Object counts](https://kubernetes.io/docs/concepts/policy/resource-quotas/#quota-on-object-count), [per-container defaults](https://kubernetes.io/docs/concepts/policy/limit-range/) and [runtime limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) solve different problems. A [seccomp profile](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/) filters Linux system calls. A process alert is a reason to investigate.

### [5 · Flight kitchen](issue-05-flight-kitchen/README.md#field-notes)

A correctly [verified signature](https://docs.sigstore.dev/cosign/verifying/verify/) and a [vulnerability scan](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-scanning.html) provide different evidence. Check the expected key or the expected identity and issuer. Verify the [provenance](https://slsa.dev/spec/v1.2/build-provenance) for the same digest. The mesh example specifically uses [Istio peer authentication](https://istio.io/latest/docs/reference/config/security/peer_authentication/). Coverage, policy scope and exceptions matter. A [webhook call failure](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/#failure-policy) follows its failure policy. An explicit denial still denies the request even with `Ignore`.

### [6 · Customs](issue-06-customs/README.md#field-notes)

Use [CSF 2.0’s six functions](https://csrc.nist.gov/glossary/term/csf_function) including Govern. The wheel-to-belt sequence is a memory aid for concurrent functions. [STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats) categorizes threats. [CIS](https://www.cisecurity.org/benchmark/kubernetes) recommends configurations. A [kube-bench result](https://aquasecurity.github.io/kube-bench/latest/flags-and-commands/) has a scope and can leave manual tests outstanding. [SPDX](https://spdx.dev/use/specifications/) and [CycloneDX](https://cyclonedx.org/capabilities/sbom/) can express inventories. The levels in the notes refer specifically to the [SLSA v1.2 Build track](https://slsa.dev/spec/v1.2/build-track-basics). A tool report by itself cannot establish overall compliance.

## Recheck an edition

[Run the offline checks](../README.md#build-from-source) after editing. The checks reconcile the blueprint, practice distribution, examples, source links, reading order, edition identifiers and text. They parse API excerpts in illustrative objects under strict Kubernetes schemas. This validates structure only. Runtime outcomes depend on actual cluster configuration. No workload is deployed.
