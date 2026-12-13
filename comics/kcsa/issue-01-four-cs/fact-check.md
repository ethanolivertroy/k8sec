# Issue 1 fact check

Reviewed 13 December 2026. This review covers the printed story, the study pages, the six original quiz cases and the series outline. The example is a fictional incident. The study pack supplied ideas for the story. Its answer keys are study notes, and the links below are the evidence for the published explanations.

## What to take from each scene

### Pages 1, 4 and 9–13 · What does 14% mean?

The [Linux Foundation KCSA outline](https://training.linuxfoundation.org/certification/kubernetes-and-cloud-native-security-associate-kcsa/) assigns 14% to the entire first domain. It also lists controls and frameworks, infrastructure, isolation, artifact security and workloads. The 4Cs are one topic in that domain. No single issue or quiz establishes readiness. Each of the other five domains has a [separate issue](../README.md). Page references here use the standalone edition.

The nested Cloud → Cluster → Container → Code diagram follows the [earlier Kubernetes overview](https://raw.githubusercontent.com/kubernetes/website/release-1.27/content/en/docs/concepts/security/overview.md). The [current Kubernetes guidance](https://kubernetes.io/docs/concepts/security/cloud-native-security/) also organizes controls by lifecycle. These are complementary ways to study. Application hardening can limit damage while an overly broad cloud role still needs correction.

### Pages 2–3 and question 1 · What linked the miner to image B?

Sora has three pieces of evidence. The deployed digest differs from the approved digest for the same platform. The registry log records the tag change. The lab finds the miner in image B. Only the last observation establishes what the image contained. Running as root increases risk, and a movable tag makes the release harder to identify. Neither fact alone diagnoses the alert or proves a cluster-wide compromise.

- [Kubernetes image names and pull behavior](https://kubernetes.io/docs/concepts/containers/images/) explains how a tag can move while a digest identifies fixed content. A tag change does not replace a running container. The story assumes the tag changed before Sora’s new Pod pulled the image.
- [Amazon ECR tag settings](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-tag-mutability.html) give a concrete way to block overwrites of protected release tags. Also limit who may push, change settings or delete artifacts. A signature check at admission cannot change registry permissions.
- [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/) checks a signature for the image against a trusted key or an expected identity and issuer. An arbitrary valid signature is insufficient. Verify [build provenance](https://slsa.dev/spec/v1.2/build-provenance) tied to that digest to check the builder, inputs and build process. None of these checks guarantees vulnerability-free code.

### Page 5 and questions 2–3 · Which credentials and which encryption?

- **Cloud.** In [the EKS shared responsibility model](https://docs.aws.amazon.com/eks/latest/userguide/security.html), AWS operates the control plane. Customers still configure workload permissions. Other products and operating modes divide duties differently.
- **Metadata.** The fortress shows the [EC2 Instance Metadata Service (IMDS) IPv4 address](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instancedata-data-retrieval.html). A Pod on EC2 with unrestricted access may obtain temporary credentials for an attached node role. Use [scoped workload identities](https://docs.aws.amazon.com/eks/latest/userguide/iam-roles-for-service-accounts.html), restrict metadata access and consider host networking separately. [IMDSv2 and hop limits](https://docs.aws.amazon.com/eks/latest/best-practices/identity-and-access-management.html) work together in common configurations. Requiring IMDSv2 alone leaves a path for clients that can request and receive a token.
- **Cluster.** [Protect API server and etcd traffic with TLS](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/). For data at rest, upstream Kubernetes [stores Secrets unencrypted by default](https://kubernetes.io/docs/concepts/configuration/secret/). Providers may change this. Verify [API server encryption, resource coverage and migration of older data](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/). Encryption at rest cannot stop an authorized API read. Keep [Secret manifests with recoverable values out of Git](https://kubernetes.io/docs/concepts/security/secrets-good-practices/).
- **Evidence.** [Kubernetes auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) records API activity according to policy and backend configuration. The registry log on page 3 belongs to a different system.

### Page 6 and question 4 · Why did the envelope get through?

A namespace scopes names and permissions. [RBAC](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) grants API actions to identities, so it can control who may read Secrets through the API. A missing grant can lead to rejection. RBAC rules are additive. There is no explicit RBAC deny rule.

With [NetworkPolicy](https://kubernetes.io/docs/concepts/services-networking/network-policies/), ordinary Pods start non-isolated in each direction. Policies require enforcement by the network implementation. Combine applicable allows for each direction. For a new Pod-to-Pod TCP connection, check source egress **and** destination ingress. The quiz assumes ordinary Pods without host networking, no proxies, and a direct connection. A separate [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/) can bound aggregate consumption in a namespace.

### Pages 7–8 and 14 · What did the hardening change?

- [The Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/) covers minimal images, scans, patching, workload privileges and service account token mounting. Image scanning identifies known issues. The team must still remediate them and roll out the corrected image.
- [The Linux Pod example](pod.yaml) uses a reserved example domain and dummy digest. It illustrates field placement. [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) can both set `runAsNonRoot`, `runAsUser` and `seccompProfile`. Container values take precedence for overlapping settings, subject to admission constraints. `runAsNonRoot` requires a non-root identity. Here `runAsUser` chooses UID 10001.
- In this example `allowPrivilegeEscalation`, `readOnlyRootFilesystem` and `capabilities.drop` belong on the container. A read-only root filesystem still allows separately mounted writable volumes. `automountServiceAccountToken: false` disables [automatic credential injection](https://kubernetes.io/docs/concepts/security/service-accounts/). Validate the image’s user and writable path requirements before adapting the example.
- The [CIS Kubernetes Benchmark](https://www.cisecurity.org/benchmark/kubernetes) is a configuration baseline. A scan alone cannot demonstrate that a live connection is blocked. Test intended and unintended paths separately.
- The next issue concerns [cluster components](https://kubernetes.io/docs/concepts/overview/components/). The API server and etcd are control plane components. The kubelet is a node agent.

### Questions 5–6 · Which control actually enforces the rule?

- [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/) applies [predefined Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/). The Restricted **level** and enforce **mode** are different settings. An arbitrary team label needs a custom rule, such as a [ValidatingAdmissionPolicy and matching binding with Deny](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/). This API is stable from Kubernetes 1.30. [PodSecurityPolicy was removed in 1.25](https://kubernetes.io/docs/concepts/security/pod-security-policy/).
- [Validate inputs](https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html) and [bind SQL values as parameters](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html). TLS protects the connection. A process running as a non-root user still sends whatever SQL the application constructed. The SCA shield on page 7 means [software composition analysis](https://owasp.org/www-project-dependency-check/), which can flag known vulnerable dependencies.

## Study pack notes

The source material was the overview module in the supplied KCSA study pack, especially its lessons on cloud responsibility, infrastructure, isolation, repositories and application code, plus the overview practice set. The incident, dialogue, art, questions and explanations here are original. No course files, book pages, screenshots or exam items are distributed.

| Study prompt | What changed in this issue |
|---|---|
| A compromised workload | The alert starts an investigation. Sora needs evidence to identify the image. |
| Separate environments | The envelope still reaches prod until an enforced policy closes the path. |
| A signed release | The quiz separates tag protection from signer verification. |
| Sensitive configuration | The Secret question asks what evidence establishes encryption at rest. |
| Required labels | A custom admission rule checks the label. PSA enforces the preset standards. |
| Query construction | Sora binds the value through the database driver. |

The checks above apply to material used here. The other course modules, mock exams and books in the archive have not undergone a line-by-line audit. Schema validation checks the Pod's structure only. No cluster was deployed for this review.
