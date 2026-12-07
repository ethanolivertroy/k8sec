#[derive(Clone, Debug)]
pub struct AtlasChapter {
    pub id: &'static str,
    pub title: &'static str,
    pub domain: &'static str,
    pub exam_weight: &'static str,
    pub subtitle: &'static str,
    #[allow(dead_code)]
    pub diagram_mermaid: &'static str,
    pub deep_dive_markdown: &'static str,
}

pub const ATLAS_CHAPTERS: &[AtlasChapter] = &[
    AtlasChapter {
        id: "four-cs",
        title: "The 4C's of Cloud Native Security",
        domain: "Overview of Cloud Native Security",
        exam_weight: "14% of KCSA",
        subtitle: "Layered defense-in-depth from Cloud infrastructure inward to Application Code.",
        diagram_mermaid: r#"flowchart TD
    subgraph Cloud["1. Cloud / Infrastructure (VPC, IAM, KMS, IMDSv2)"]
      direction TB
      subgraph Cluster["2. Cluster (Control Plane TLS, RBAC, PSA, NetworkPolicies)"]
        direction TB
        subgraph Container["3. Container (Distroless, Signed Digest, Non-Root, Seccomp)"]
          direction TB
          Code["4. Code (TLS, Input Validation, SAST/SCA, Least Privilege)"]
        end
      end
    end"#,
        deep_dive_markdown: r#"### Why the 4C's Matter on the KCSA Exam

Security in Cloud Native systems is **concentric**. Hardening an inner layer cannot compensate for a weak outer layer:

1. **Cloud (or Data Center):** Physical & virtual infrastructure, VPC firewalls, KMS encryption keys, Cloud IAM, and blocking Pod access to instance metadata (`169.254.169.254`).
2. **Cluster:** Securing Kubernetes components (`kube-apiserver`, `etcd`, `kubelet`), RBAC, Pod Security Admission, NetworkPolicies, and Audit Logging.
3. **Container:** Minimal/distroless base images, CVE scanning, cryptographic image signing (Cosign), pinned SHA256 digests, and runtime sandboxing (gVisor/Kata).
4. **Code:** Secure coding practices, TLS everywhere, dependency scanning (SBOM/SCA), and avoiding hardcoded secrets.

```diff
- image: myorg/web:latest
- runAsUser: 0
+ image: myorg/web@sha256:9f86d081884c7d659a2feaa0c55ad015
+ runAsNonRoot: true
+ readOnlyRootFilesystem: true
+ allowPrivilegeEscalation: false
```"#,
    },
    AtlasChapter {
        id: "api-pipeline",
        title: "Kubernetes API Request Security Pipeline",
        domain: "Kubernetes Security Fundamentals",
        exam_weight: "22% of KCSA",
        subtitle: "Exact order of gates every request must clear before reaching etcd.",
        diagram_mermaid: r#"flowchart LR
    Req["kubectl / Workload"] -->|1. HTTPS TLS| AuthN["2. AuthN (Cert/OIDC/SA JWT)"]
    AuthN -->|Verified User| AuthZ["3. AuthZ (Node, RBAC)"]
    AuthZ -->|Allowed| Mut["4. Mutating Admission"]
    Mut -->|Schema Check| Val["5. Validating Admission (PSA)"]
    Val -->|Encrypted| Etcd[("6. etcd Storage")]
    AuthN -. 401 .-> Deny["Rejected"]
    AuthZ -. 403 .-> Deny
    Val -. 403 .-> Deny"#,
        deep_dive_markdown: r#"### Memorize This Order for the Exam!

Every API call goes through **kube-apiserver** in strict sequence:

1. **Transport Security (TLS):** All clients talk HTTPS on port `6443`.
2. **Authentication (AuthN):** *Who are you?* X.509 client certs, OIDC JWTs, Webhook tokens, or ServiceAccount projected tokens. Failures return **401 Unauthorized**.
3. **Authorization (AuthZ):** *Are you allowed to do this verb on this resource?* Mode should be `--authorization-mode=Node,RBAC` (never `AlwaysAllow`). Failures return **403 Forbidden**.
4. **Mutating Admission Controllers:** Can modify the object (e.g., inject sidecars, set defaults). Run **before** Validating Admission.
5. **Validating Admission Controllers:** Inspect final object and accept/reject (e.g., `PodSecurity`, `NodeRestriction`, OPA/Kyverno webhooks).
6. **Persistence in etcd:** Encrypted at rest via `EncryptionConfiguration` (KMS v2 / AES-CBC).

```yaml
# Hardened kube-apiserver flags
--anonymous-auth=false
--authorization-mode=Node,RBAC
--enable-admission-plugins=NodeRestriction,PodSecurity
--audit-policy-file=/etc/kubernetes/audit-policy.yaml
--encryption-provider-config=/etc/kubernetes/enc.yaml
```"#,
    },
    AtlasChapter {
        id: "control-plane",
        title: "Control Plane & Cluster Component Hardening",
        domain: "Kubernetes Cluster Component Security",
        exam_weight: "22% of KCSA",
        subtitle: "Mutual TLS, localhost bindings, etcd encryption, and Kubelet lockdown.",
        diagram_mermaid: r#"flowchart TD
    subgraph CP["Control Plane"]
      API["kube-apiserver (:6443 mTLS)"]
      Etcd[("etcd (:2379 mTLS + KMS Enc)")]
      CM["controller-manager (127.0.0.1)"]
      Sched["scheduler (127.0.0.1)"]
      API <--> Etcd
      CM --> API
      Sched --> API
    end
    subgraph Node["Worker Node"]
      Kubelet["Kubelet (:10250 Webhook AuthZ, readOnlyPort=0)"]
      CRI["containerd / CRI-O"]
      Kubelet --> CRI
    end
    API <-->|"mTLS + NodeRestriction"| Kubelet"#,
        deep_dive_markdown: r#"### High-Yield Component Security Checklist

- **etcd:** The crown jewels. Only `kube-apiserver` should talk to it. Require `--client-cert-auth=true`, `--peer-client-cert-auth=true`, and encrypt Secrets at rest with `EncryptionConfiguration`.
- **kube-controller-manager:** Bind to `127.0.0.1`, set `--profiling=false`, and enable `--use-service-account-credentials=true` for per-controller RBAC isolation.
- **kube-scheduler:** Bind to `127.0.0.1`, set `--profiling=false`, and use Taints/Tolerations to isolate sensitive workloads.
- **Kubelet (`systemd` service, NOT a static pod):** Runs directly on the host via `kubelet.service` (find its live config with `ps aux | grep kubelet` → `--config=/var/lib/kubelet/config.yaml`; reload with `systemctl restart kubelet`). Set `authentication.anonymous.enabled: false`, `authorization.mode: Webhook`, `readOnlyPort: 0` (disable port 10255!), and `rotateCertificates: true`.
- **PKI:** Separate CAs for Cluster (`ca.crt`), etcd (`etcd/ca.crt`), and front-proxy. Check expiry with `kubeadm certs check-expiration`."#,
    },
    AtlasChapter {
        id: "pod-security",
        title: "Pod Security Standards (PSS) & Admission (PSA)",
        domain: "Kubernetes Security Fundamentals",
        exam_weight: "22% of KCSA",
        subtitle: "Built-in replacement for PodSecurityPolicy with 3 profiles and 3 modes.",
        diagram_mermaid: r#"flowchart LR
    NS["Namespace Labels"] --> PSA{"PodSecurity Admission"}
    PSA -->|"enforce"| E["Rejects Non-Compliant Pods"]
    PSA -->|"audit"| A["Logs Audit Annotation (Allows)"]
    PSA -->|"warn"| W["CLI Warning to User (Allows)"]
    subgraph Levels["PSS Profiles (Cumulative)"]
      L1["Privileged (Unrestricted)"] --> L2["Baseline (No hostPath/privileged/hostNet)"]
      L2 --> L3["Restricted (Non-Root, Drop ALL, Seccomp)"]
    end"#,
        deep_dive_markdown: r#"### PSS vs. PSA Exam Essentials

- **PodSecurityPolicy (PSP)** was deprecated in v1.21 and removed in v1.25. **PSS + PSA** is the built-in replacement.
- **3 Profiles:**
  - `privileged`: Unrestricted (for CNI/storage system DaemonSets).
  - `baseline`: Blocks known privilege escalations (`privileged: true`, `hostNetwork`, `hostPID`, `hostIPC`, `hostPath`).
  - `restricted`: Hardened production posture (`runAsNonRoot: true`, `allowPrivilegeEscalation: false`, `capabilities.drop: ["ALL"]`, `seccompProfile.type: RuntimeDefault`).
- **3 Modes (combinable per namespace!):** `enforce`, `audit`, `warn`. Only **one** profile level per mode per namespace.

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: production
  labels:
    pod-security.kubernetes.io/enforce: restricted
    pod-security.kubernetes.io/audit: restricted
    pod-security.kubernetes.io/warn: restricted
```"#,
    },
    AtlasChapter {
        id: "rbac-identity",
        title: "RBAC, ServiceAccounts & Least-Privilege Identity",
        domain: "Kubernetes Security Fundamentals",
        exam_weight: "22% of KCSA",
        subtitle: "Additive-only access control linking Subjects, Bindings, and Roles.",
        diagram_mermaid: r#"flowchart LR
    S["Subject: User / Group / ServiceAccount"] --> RB["RoleBinding (1 Namespace)"]
    S --> CRB["ClusterRoleBinding (All Namespaces)"]
    RB --> R["Role (Namespace Scope)"]
    RB --> CR1["ClusterRole (Scoped to RB's Namespace!)"]
    CRB --> CR2["ClusterRole (Cluster-Wide + Nodes/PVs)"]"#,
        deep_dive_markdown: r#"### RBAC Rules That Always Appear on KCSA

- **RBAC is purely additive:** Everything is denied by default; there are **no deny rules**.
- **Role vs. ClusterRole:**
  - `Role` grants permissions within a single namespace.
  - `ClusterRole` defines cluster-scoped permissions OR reusable namespaced rules.
- **The Classic Exam Trick:** Binding a `ClusterRole` via a **`RoleBinding`** restricts those permissions **only to the RoleBinding's namespace**!
- **ServiceAccounts:** Always set `automountServiceAccountToken: false` on Pods that don't call the Kubernetes API, and never grant permissions to the `default` ServiceAccount.

```sh
# Test effective permissions before deploying
kubectl auth can-i list secrets -n prod --as=system:serviceaccount:prod:web-sa
```"#,
    },
    AtlasChapter {
        id: "network-security",
        title: "Network Policies, CNI & Service Mesh Zero-Trust",
        domain: "Platform Security",
        exam_weight: "16% of KCSA",
        subtitle: "Eliminating flat cluster networking with L3/L4 NetworkPolicies and L7 mTLS.",
        diagram_mermaid: r#"flowchart LR
    Ext["External Client"] -->|TLS 1.3| Ing["Ingress / Gateway"]
    Ing -->|"L3/L4 NetworkPolicy"| FE["Frontend Pod"]
    FE <-->|"L7 mTLS (Istio/Linkerd)"| BE["Backend Pod"]
    BE -->|"TCP 5432 Only"| DB[("Database Pod")]
    Rogue["Compromised Pod"] -. "Blocked (Default Deny)" .-> DB"#,
        deep_dive_markdown: r#"### Zero-Trust Kubernetes Networking

- **Flat by default:** Without NetworkPolicies, every Pod can talk to every other Pod in any namespace.
- **CNI Requirement:** `kube-proxy` does **not** enforce NetworkPolicies — you need a NetworkPolicy-capable CNI (Calico, Cilium, Antrea).
- **Default Deny First:** Always apply a `podSelector: {}` default-deny policy for both `Ingress` and `Egress`, then allow only required paths (don't forget UDP/TCP 53 for CoreDNS!).
- **L3/L4 vs. L7:** Native `NetworkPolicy` filters by IP/CIDR/Pod/Namespace/Port (L3/L4). Use a **Service Mesh** (Istio/Linkerd) or Cilium for **mTLS**, SPIFFE identities, and HTTP path/method (L7) authorization."#,
    },
    AtlasChapter {
        id: "threat-model",
        title: "Kubernetes Threat Model & Attack Surface",
        domain: "Kubernetes Threat Model",
        exam_weight: "16% of KCSA",
        subtitle: "STRIDE, MITRE ATT&CK for Containers, privilege escalation, and persistence.",
        diagram_mermaid: r#"flowchart TD
    Entry["Initial Access (Vulnerable App / Leaked Kubeconfig)"] --> Exec["Execution (RCE in Container)"]
    Exec --> Esc["Privilege Escalation (Privileged Pod / hostPath / Broad RBAC)"]
    Esc --> Lat["Lateral Movement (Flat Network / Steal SA Token / IMDS)"]
    Lat --> Pers["Persistence (Rogue DaemonSet / CronJob / MutatingWebhook)"]
    Lat --> Exfil["Sensitive Data Access (etcd / Secrets)"]"#,
        deep_dive_markdown: r#"### STRIDE Mapped to Kubernetes Defenses

| Threat | Kubernetes Attack Example | Primary Defense |
|---|---|---|
| **Spoofing** | Stolen SA token or unsigned cert | mTLS, OIDC, bound short-lived SA tokens |
| **Tampering** | Mutable `:latest` image or writable FS | Cosign signatures, `readOnlyRootFilesystem` |
| **Repudiation** | Attacker deletes pods to hide tracks | Off-node `kube-apiserver` Audit Logs |
| **Info Disclosure** | Reading plaintext Secrets in etcd | `EncryptionConfiguration` (KMS v2) + tight RBAC |
| **Denial of Service** | Fork bomb / API request flood | `ResourceQuota`, `LimitRange`, API Priority & Fairness |
| **Elevation of Privilege** | Container escape via `privileged: true` | Restricted PSA, `allowPrivilegeEscalation: false`, drop `ALL` |"#,
    },
    AtlasChapter {
        id: "supply-chain",
        title: "Supply Chain, Runtime Isolation & Compliance",
        domain: "Compliance and Security Frameworks",
        exam_weight: "10% of KCSA",
        subtitle: "SBOM, SLSA, Cosign, gVisor/Kata sandboxing, Falco, and CIS Benchmarks.",
        diagram_mermaid: r#"flowchart LR
    Code["Git + Signed Commit"] --> Build["CI + SBOM (SPDX/CycloneDX)"]
    Build --> Scan["CVE Scan (Trivy)"]
    Scan --> Sign["Cosign Sign (SLSA)"]
    Sign --> Gate{"Admission Verify (Kyverno/OPA)"}
    Gate --> Iso["Sandboxed Runtime (gVisor / Kata / Seccomp)"]
    Iso --> Det["Runtime eBPF Detection (Falco)"]"#,
        deep_dive_markdown: r#"### Supply Chain, Isolation & Compliance Essentials

- **Image Hardening:** Use distroless/scratch images, pin SHA256 digests, scan in CI (Trivy/Grype), and verify Cosign signatures at Admission.
- **SBOM & SLSA:** Track every dependency with SPDX or CycloneDX SBOMs and verify build provenance with SLSA attestations.
- **Runtime Isolation:** Standard `runc` containers share the host kernel (Namespaces + cgroups + Seccomp + AppArmor/SELinux). Use `RuntimeClass` with **gVisor** (user-space kernel) or **Kata Containers** (microVMs) for untrusted multi-tenant workloads.
- **Compliance & Auditing:** Automate **CIS Kubernetes Benchmark** checks with `kube-bench`, **NSA/CISA** checks with `Kubescape`, and detect live anomalies with **Falco** (eBPF)."#,
    },
];

pub fn find_chapter(id: &str) -> &'static AtlasChapter {
    ATLAS_CHAPTERS
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&ATLAS_CHAPTERS[0])
}
