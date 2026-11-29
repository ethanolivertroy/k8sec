# KCSA live-bank audit: IDs 135–254

Reviewed all 120 assigned records, including answer options, answer indices, explanations, takeaways, and each distinct repeated diagram/YAML template. The JSON companion contains one coverage record per ID and proposed replacement fields. No live-bank changes were made by this reviewer.

The review proposes changes to 108 records; 12 need no changes. Many changes correct a repeated enrichment template rather than a question's marked answer. Sources remain in audit notes, separate from the clean candidate bank.

## Material corrections

| IDs | Finding and proposed correction |
| --- | --- |
| 162 | A single-choice item had two answers and treated privileged mode as unable to expose Secrets indirectly. Distinguish API authorization from node compromise. |
| 193 | A Role is namespaced; correct the explanation that called it non-namespaced. |
| 203 | Compromised Pods, ConfigMaps, and PersistentVolumes can be security-critical too. Include all five resource types in risk-based auditing. |
| 204 | PodSecurityPolicy was deprecated in 1.21 and removed in 1.25. |
| 209 | Use exact audit-policy fields; `level` is singular and stages are omitted using `omitStages`. |
| 213 | `serviceAccount` remains a deprecated alias; it is not nonexistent. Retain `serviceAccountName` as the recommended field. |
| 166, 176 | ConfigMaps can also use RBAC and API-server encryption; do not claim those capabilities are unique to Secrets. |
| 157, 169 | PodSecurity is enabled by default in current versions; restrictive namespace policy still needs configuration. |
| 183, 191, 198, 206 | Clarify container-level settings and avoid implying a global Pod `allowPrivilegeEscalation` field. Q183 uses an explicit non-root configuration instead of assuming every policy mode has identical requirements. |
| 151, 174 | Resource encryption is configured in kube-apiserver. Prefer managed KMS v2 over presenting AES-CBC as recommended hardening. |
| 161, 173 | Enforcement is plugin-specific, not universally iptables; qualify Amazon VPC CNI's supported environment and remove archived Weave from the current-choice list. |
| 218, 223, 224 | Distinguish file auditing from webhook auditing, egress-only isolation from both directions, and Pod selection from actual traffic rules. |
| 236 | RoleBinding can reference a Role or ClusterRole; remove the competing valid distractor. |
| 245, 246 | Scanning detects vulnerabilities; remediation is separate. Kubesec assesses manifest settings, not container package CVEs. |

## Repeated instructional corrections

API request diagrams now distinguish reads from writes: not every request traverses admission and persistence. Audit-stage diagrams treat `ResponseStarted` as a long-running-request stage rather than a mandatory step. Secret-volume examples have correct container mount scope and no longer promise that files cannot leak through application logs. NetworkPolicy takeaways describe union semantics and documented exceptions. Non-root, filesystem, and privilege restrictions are described as specific controls rather than comprehensive compromise prevention. Configuration phrases that inverted `--anonymous-auth=false` and `automountServiceAccountToken: false` are corrected.

## Primary evidence

- [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/) and [API server flags](https://kubernetes.io/docs/reference/command-line-tools-reference/kube-apiserver/) explain request handling and plugin configuration.
- [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) and [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) establish role scope, binding behavior, and indirect access risks.
- [Pod API](https://kubernetes.io/docs/reference/kubernetes-api/workload-resources/pod-v1/) and [security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) define valid field scope, precedence, and effects.
- [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/), [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/), and [removed PodSecurityPolicy](https://kubernetes.io/docs/concepts/security/pod-security-policy/) distinguish profiles, admission behavior, and version history.
- [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) defines policy levels, backend configuration, lifecycle stages, and overhead.
- [Secrets](https://kubernetes.io/docs/concepts/configuration/secret/), [ConfigMaps](https://kubernetes.io/docs/concepts/configuration/configmap/), and [encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) establish storage and protection limits.
- [NetworkPolicy](https://kubernetes.io/docs/concepts/services-networking/network-policies/) establishes enforcement prerequisites, union semantics, scope, and exceptions. [Amazon VPC CNI](https://docs.aws.amazon.com/eks/latest/userguide/cni-network-policy.html), [Calico](https://docs.tigera.io/calico/latest/about), and [Cilium](https://docs.cilium.io/en/stable/security/policy/) document their own support.
- [Kubesec](https://kubesec.io/) and [Trivy vulnerability scanning](https://trivy.dev/docs/latest/scanner/vulnerability/) distinguish manifest risk assessment from known-vulnerability detection.

## Validation and limits

Coverage IDs are exactly 135–254, without duplication. Every coverage entry has primary evidence URLs. Proposed records retain valid answer indices, matching single/multiple-choice cardinality, and synchronized exam anchors when answers change. Mermaid replacements were checked structurally as flowcharts; the parent should run the repository's semantic diagram tests after applying all reviewers' corrections. Configuration examples are fragments; no real cluster deployment or enforcement test was performed. A local Role dry-run could not complete because its configured credential plugin was unavailable; syntax was checked against official RBAC documentation instead. Current fetched Kubernetes pages identify themselves as v1.37, so version-sensitive behavior is qualified.
