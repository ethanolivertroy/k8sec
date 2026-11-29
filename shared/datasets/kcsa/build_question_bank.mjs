#!/usr/bin/env node
/**
 * Builds the enriched 310-question KCSA visual study bank (`data/questions.json`)
 * from `/Users/troy/Git/Github/kubernetes-security-kcsa-mock/src/exported-questions/*.mjs`.
 *
 * Every question receives:
 * - Normalized domain & subdomain (trimmed, clean)
 * - Tailored Mermaid architecture diagram (`diagram_mermaid`) compatible with `rune-mermaid`
 * - `diagram_title` and `diagram_caption`
 * - `yaml_diff`: optional `{ title, insecure, secure }` or `yaml_example`
 * - `key_takeaways`: concise bullet points for rapid KCSA exam recall
 * - `atlas_topic_id`: deep link into the interactive K8s Security Architecture Atlas
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const SRC_DIR =
  process.env.KCSA_SOURCE_DIR ||
  "/Users/troy/Git/Github/kubernetes-security-kcsa-mock/src/exported-questions";
const OUT_FILE = process.env.KCSA_OUTPUT_FILE || path.join(__dirname, "questions.json");
const CORRECTIONS_FILE = path.join(__dirname, "question-corrections.json");

const SUBDOMAIN_VISUALS = {
  "The 4Cs of Cloud Native Security": {
    atlas_topic_id: "four-cs",
    diagram_title: "The 4C's of Cloud Native Security (Defense in Depth)",
    diagram_caption: "Security layers nest inward: a flaw in Cloud or Cluster undermines Container and Code hardening.",
    diagram_mermaid: `flowchart TD
    subgraph Cloud["1. Cloud / Infrastructure"]
      direction TB
      subgraph Cluster["2. Cluster (Control Plane + Nodes)"]
        direction TB
        subgraph Container["3. Container (Image + Runtime)"]
          direction TB
          Code["4. Code (App Logic + TLS + Deps)"]
        end
      end
    end
    Attack["External Threat"] -.-> Cloud
    Cloud --> Cluster --> Container --> Code`,
    yaml_diff: {
      title: "Defense-in-Depth Pod Spec (Container + Code Layer)",
      insecure: `apiVersion: v1
kind: Pod
metadata:
  name: web-app
spec:
  containers:
    - name: app
      image: myorg/web:latest`,
      secure: `apiVersion: v1
kind: Pod
metadata:
  name: web-app
spec:
  securityContext:
    runAsNonRoot: true
    seccompProfile:
      type: RuntimeDefault
  containers:
    - name: app
      image: myorg/web@sha256:9f86d08...
      securityContext:
        allowPrivilegeEscalation: false
        readOnlyRootFilesystem: true
        capabilities:
          drop: ["ALL"]`,
    },
    key_takeaways: [
      "The 4C's order from outermost to innermost: Cloud → Cluster → Container → Code.",
      "Hardening Code alone cannot protect against a compromised Cloud IAM or Cluster API server.",
      "Each layer applies independent controls (defense in depth).",
    ],
  },

  "Cloud Provider and Infrastructure Security": {
    atlas_topic_id: "four-cs",
    diagram_title: "Cloud Infrastructure Trust Boundary",
    diagram_caption: "Cloud IAM, VPC firewalls, KMS, and IMDSv2 form the outer perimeter protecting cluster nodes.",
    diagram_mermaid: `flowchart LR
    Internet["Internet"] --> WAF["Cloud WAF / LB"]
    WAF --> VPC["Private VPC / Subnet"]
    subgraph VPC["Cloud VPC"]
      CP["Control Plane API"]
      Nodes["Worker Nodes"]
      IMDS["Metadata Service (IMDSv2)"]
    end
    IAM["Cloud IAM / KMS"] --> CP
    Nodes -. "Block 169.254.169.254" .-> IMDS`,
    yaml_diff: {
      title: "Block Cloud Metadata (IMDS) Access from Pods",
      insecure: `# No egress policy: any compromised Pod can query
# http://169.254.169.254/latest/meta-data/iam/
# and steal node IAM credentials!`,
      secure: `apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: deny-cloud-metadata
spec:
  podSelector: {}
  policyTypes: ["Egress"]
  egress:
    - to:
        - ipBlock:
            cidr: 0.0.0.0/0
            except:
              - 169.254.169.254/32`,
    },
    key_takeaways: [
      "Cloud layer security covers VPC isolation, KMS encryption, IAM least privilege, and IMDS protection.",
      "Always restrict Pod egress to 169.254.169.254/32 to prevent cloud credential theft.",
    ],
  },

  "Artifact Repository and Image Security": {
    atlas_topic_id: "supply-chain",
    diagram_title: "Secure Container Image Supply Chain",
    diagram_caption: "Images are built minimal (distroless), scanned for CVEs, signed with Cosign, and verified at admission.",
    diagram_mermaid: `flowchart LR
    Src["Git Repo"] --> Build["CI Build (Distroless)"]
    Build --> Scan["CVE Scan (Trivy / Grype)"]
    Scan --> Sign["Sign + SBOM (Cosign)"]
    Sign --> Reg[("Private Registry")]
    Reg --> Adm{"Admission Verify"}
    Adm -->|Verified Digest| Pod["Running Pod"]
    Adm -->|Unsigned / Critical CVE| Block["Rejected"]`,
    yaml_diff: {
      title: "Pin Immutable Image Digests Instead of Mutable Tags",
      insecure: `containers:
  - name: api
    image: registry.corp.io/api:latest
    imagePullPolicy: IfNotPresent`,
      secure: `containers:
  - name: api
    image: registry.corp.io/api@sha256:4b825dc642cb6eb9a060e54bf8d69288fbee4904
    imagePullPolicy: Always`,
    },
    key_takeaways: [
      "Use minimal/distroless base images to shrink attack surface (no shell, no package manager).",
      "Pin images by immutable SHA256 digest rather than mutable `:latest` tags.",
      "Sign artifacts (Cosign/Notary) and verify signatures in an Admission Controller (Kyverno/OPA).",
    ],
  },

  "Isolation Techniques": {
    atlas_topic_id: "runtime-isolation",
    diagram_title: "Container Isolation Spectrum (Shared Kernel vs. Sandboxed)",
    diagram_caption: "Standard containers share the host Linux kernel; gVisor and Kata Containers add stronger isolation boundaries.",
    diagram_mermaid: `flowchart TD
    subgraph Standard["Standard Container (runc)"]
      C1["App"] --> NS["Namespaces + cgroups + Seccomp"]
      NS --> HK1["Shared Host Kernel"]
    end
    subgraph GVisor["gVisor (runsc)"]
      C2["App"] --> Sentry["User-Space Kernel (Sentry)"]
      Sentry --> HK2["Host Kernel (Minimal Syscalls)"]
    end
    subgraph Kata["Kata Containers"]
      C3["App"] --> GK["Dedicated Guest Kernel"]
      GK --> VM["MicroVM / Hypervisor"]
    end`,
    yaml_diff: {
      title: "Enforce Sandboxed RuntimeClass (gVisor / Kata)",
      insecure: `apiVersion: v1
kind: Pod
metadata:
  name: untrusted-job
spec:
  containers:
    - name: runner
      image: untrusted/code:v1`,
      secure: `apiVersion: v1
kind: Pod
metadata:
  name: untrusted-job
spec:
  runtimeClassName: gvisor
  containers:
    - name: runner
      image: untrusted/code@sha256:abc123...
      securityContext:
        seccompProfile:
          type: RuntimeDefault`,
    },
    key_takeaways: [
      "Linux Namespaces isolate visibility (PID, NET, MNT, IPC, UTS, USER); cgroups limit resources.",
      "Seccomp filters syscalls; AppArmor/SELinux enforce Mandatory Access Control (MAC).",
      "RuntimeClass selects sandboxed runtimes like gVisor (user-space kernel) or Kata (microVMs).",
    ],
  },

  "Workload and Application Code Security": {
    atlas_topic_id: "four-cs",
    diagram_title: "Workload & Code Security Controls",
    diagram_caption: "Secure coding, SAST/DAST, dependency scanning, and read-only filesystems prevent app-level compromise.",
    diagram_mermaid: `flowchart LR
    Code["App Source"] --> SAST["SAST / Linting"]
    SAST --> SCA["Dependency / SBOM Check"]
    SCA --> Build["Minimal Container"]
    Build --> DAST["DAST / Fuzzing"]
    DAST --> Runtime["Pod: Non-Root + ReadOnly FS"]`,
    yaml_diff: {
      title: "Harden Workload Runtime SecurityContext",
      insecure: `containers:
  - name: app
    image: app:1.0
    securityContext:
      runAsUser: 0`,
      secure: `containers:
  - name: app
    image: app:1.0
    securityContext:
      runAsNonRoot: true
      runAsUser: 10001
      readOnlyRootFilesystem: true
      allowPrivilegeEscalation: false
      capabilities:
        drop: ["ALL"]`,
    },
    key_takeaways: [
      "Shift-left testing: SAST inspects source code, SCA audits dependencies, DAST tests running apps.",
      "Enforce `readOnlyRootFilesystem: true` and drop `ALL` Linux capabilities.",
    ],
  },

  "Controls and Frameworks": {
    atlas_topic_id: "compliance",
    diagram_title: "Kubernetes Security Controls & Frameworks Map",
    diagram_caption: "CIS Benchmarks, NSA/CISA Hardening Guide, and NIST SP 800-190 translate principles into testable checks.",
    diagram_mermaid: `flowchart TD
    Policy["Security Governance"] --> CIS["CIS Kubernetes Benchmark"]
    Policy --> NSA["NSA / CISA Hardening Guide"]
    Policy --> NIST["NIST SP 800-190"]
    CIS --> KubeBench["kube-bench (Automated Audit)"]
    NSA --> Kubescape["Kubescape / OPA Gatekeeper"]
    NIST --> Supply["Image + Registry + Runtime Controls"]`,
    yaml_diff: {
      title: "Run CIS Benchmark Audit on Cluster Nodes",
      insecure: `# Manual ad-hoc checks miss API server & kubelet flags`,
      secure: `# Automated CIS Kubernetes Benchmark verification
kube-bench run --targets master,node,etcd,policies
# OPA / Kyverno policy-as-code enforces controls continuously`,
    },
    key_takeaways: [
      "CIS Kubernetes Benchmark provides prescriptive configuration checks for control plane and worker nodes.",
      "NSA/CISA Kubernetes Hardening Guide focuses on pod security, network separation, AuthN/AuthZ, and auditing.",
    ],
  },

  "API Server": {
    atlas_topic_id: "api-pipeline",
    diagram_title: "kube-apiserver Request Security Pipeline",
    diagram_caption: "Every kubectl or controller request passes sequentially through TLS → AuthN → AuthZ → Admission → etcd.",
    diagram_mermaid: `flowchart LR
    Client["kubectl / Pod / Controller"] -->|HTTPS TLS| AuthN["1. Authentication"]
    AuthN --> AuthZ["2. Authorization (RBAC/Node)"]
    AuthZ --> Mutate["3. Mutating Admission"]
    Mutate --> Validate["4. Validating Admission (PSA)"]
    Validate --> Etcd[("5. etcd (Encrypted)")]
    AuthN -. Fail 401 .-> Reject["Denied"]
    AuthZ -. Fail 403 .-> Reject
    Validate -. Fail 403 .-> Reject`,
    yaml_diff: {
      title: "Harden kube-apiserver Security Flags",
      insecure: `kube-apiserver \\
  --anonymous-auth=true \\
  --authorization-mode=AlwaysAllow`,
      secure: `kube-apiserver \\
  --anonymous-auth=false \\
  --authorization-mode=Node,RBAC \\
  --enable-admission-plugins=NodeRestriction,PodSecurity \\
  --audit-policy-file=/etc/kubernetes/audit-policy.yaml \\
  --encryption-provider-config=/etc/kubernetes/enc.yaml`,
    },
    key_takeaways: [
      "kube-apiserver is the ONLY component that talks directly to etcd.",
      "Never use `--authorization-mode=AlwaysAllow`; always use `Node,RBAC`.",
      "Disable `--anonymous-auth=false` and enable `NodeRestriction` + `PodSecurity` admission plugins.",
    ],
  },

  "Etcd": {
    atlas_topic_id: "control-plane",
    diagram_title: "etcd Security: mTLS in Transit & Encryption at Rest",
    diagram_caption: "etcd stores all cluster state and Secrets. Compromise of etcd equals full cluster compromise.",
    diagram_mermaid: `flowchart LR
    API["kube-apiserver"] <-->|"mTLS (--cert-file / --client-cert-auth)"| Etcd[("etcd Cluster")]
    Etcd <-->|"Peer mTLS (--peer-client-cert-auth)"| Peer[("etcd Peer")]
    Enc["EncryptionConfiguration (KMS v2 / AES-CBC)"] --> API
    Etcd --> Disk[("Encrypted Disk / Backup")]`,
    yaml_diff: {
      title: "Encrypt Kubernetes Secrets at Rest in etcd",
      insecure: `# Default: Secrets are stored as base64 (plaintext!) in etcd`,
      secure: `apiVersion: apiserver.config.k8s.io/v1
kind: EncryptionConfiguration
resources:
  - resources: ["secrets"]
    providers:
      - aescbc:
          keys:
            - name: key1
              secret: <32-byte-base64-key>
      - identity: {}`,
    },
    key_takeaways: [
      "By default, Kubernetes Secrets are only base64-encoded in etcd, NOT encrypted.",
      "Enable `--client-cert-auth=true` and `--peer-client-cert-auth=true` on etcd.",
      "Configure `EncryptionConfiguration` (prefer KMS v2 or `aesgcm`/`aescbc`) on `kube-apiserver`.",
    ],
  },

  "Kubelet": {
    atlas_topic_id: "control-plane",
    diagram_title: "Kubelet Security & NodeRestriction Boundary",
    diagram_caption: "Kubelet runs on every worker node (port 10250). Disable anonymous auth and enforce Webhook authorization.",
    diagram_mermaid: `flowchart LR
    API["kube-apiserver"] -->|"HTTPS :10250 + Client Cert"| Kubelet["Kubelet"]
    Kubelet -->|"Webhook AuthZ"| API
    Kubelet -->|"CRI Socket"| Runtime["containerd / CRI-O"]
    Runtime --> Pods["Node Pods"]
    Attacker["Unauthenticated Pod"] -. "Blocked (anonymous: false, readOnlyPort: 0)" .-> Kubelet`,
    yaml_diff: {
      title: "Harden KubeletConfiguration",
      insecure: `authentication:
  anonymous:
    enabled: true
authorization:
  mode: AlwaysAllow
readOnlyPort: 10255`,
      secure: `authentication:
  anonymous:
    enabled: false
  x509:
    clientCAFile: /etc/kubernetes/pki/ca.crt
authorization:
  mode: Webhook
readOnlyPort: 0
protectKernelDefaults: true`,
    },
    key_takeaways: [
      "Set `authentication.anonymous.enabled: false` and `authorization.mode: Webhook` on Kubelet.",
      "Disable the unauthenticated read-only port (`readOnlyPort: 0`, previously 10255).",
      "Enable `NodeRestriction` admission plugin so a compromised Kubelet can only modify its own Node/Pods.",
    ],
  },

  "Controller Manager": {
    atlas_topic_id: "control-plane",
    diagram_title: "kube-controller-manager Security & Token Isolation",
    diagram_caption: "Controller Manager runs control loops (ReplicaSet, ServiceAccount, Node) and binds to localhost.",
    diagram_mermaid: `flowchart LR
    CM["kube-controller-manager"] -->|"mTLS :6443"| API["kube-apiserver"]
    CM -->|"--use-service-account-credentials=true"| PerCtrl["Isolated Per-Controller SAs"]
    CM -->|"--bind-address=127.0.0.1"| Local["Localhost Only (No External Exposure)"]`,
    yaml_diff: {
      title: "Harden kube-controller-manager Flags",
      insecure: `kube-controller-manager \\
  --bind-address=0.0.0.0 \\
  --use-service-account-credentials=false`,
      secure: `kube-controller-manager \\
  --bind-address=127.0.0.1 \\
  --use-service-account-credentials=true \\
  --terminated-pod-gc-threshold=100 \\
  --profiling=false`,
    },
    key_takeaways: [
      "Enable `--use-service-account-credentials=true` so each controller gets its own RBAC-scoped ServiceAccount.",
      "Bind to `127.0.0.1` and disable `--profiling=false` to shrink control-plane attack surface.",
    ],
  },

  "Scheduler": {
    atlas_topic_id: "control-plane",
    diagram_title: "kube-scheduler Security & Workload Placement",
    diagram_caption: "kube-scheduler watches unscheduled Pods and assigns Nodes using taints, tolerations, and affinity.",
    diagram_mermaid: `flowchart LR
    API["kube-apiserver"] <-->|"mTLS Watch/Bind"| Sched["kube-scheduler"]
    Sched -->|"--bind-address=127.0.0.1"| Local["Localhost Only"]
    Sched -->|"Taints / NodeAffinity"| Iso["Isolate Sensitive Workloads on Dedicated Nodes"]`,
    yaml_diff: {
      title: "Harden kube-scheduler Flags",
      insecure: `kube-scheduler \\
  --bind-address=0.0.0.0 \\
  --profiling=true`,
      secure: `kube-scheduler \\
  --bind-address=127.0.0.1 \\
  --profiling=false`,
    },
    key_takeaways: [
      "Bind `kube-scheduler` to `127.0.0.1` and set `--profiling=false`.",
      "Use Taints, Tolerations, and NodeAffinity to isolate sensitive or untrusted workloads onto separate nodes.",
    ],
  },

  "KubeProxy": {
    atlas_topic_id: "network-security",
    diagram_title: "kube-proxy Service Routing & Attack Surface",
    diagram_caption: "kube-proxy maintains iptables/IPVS rules for Kubernetes Services; it does NOT enforce NetworkPolicies (CNI does).",
    diagram_mermaid: `flowchart LR
    API["kube-apiserver"] -->|Watch Services/Endpoints| KP["kube-proxy (DaemonSet)"]
    KP --> Rules["iptables / IPVS / nftables"]
    Rules --> Traffic["ClusterIP / NodePort Routing"]
    CNI["CNI Plugin (Calico/Cilium)"] -.->|"Enforces NetworkPolicy"| Traffic`,
    yaml_diff: {
      title: "Bind kube-proxy Metrics to Localhost",
      insecure: `metricsBindAddress: "0.0.0.0:10249"`,
      secure: `metricsBindAddress: "127.0.0.1:10249"`,
    },
    key_takeaways: [
      "kube-proxy implements Kubernetes Service virtual IPs (ClusterIP/NodePort) via iptables/IPVS.",
      "kube-proxy does NOT enforce NetworkPolicies — a NetworkPolicy-capable CNI (Calico, Cilium) is required.",
    ],
  },

  "Container Runtime": {
    atlas_topic_id: "runtime-isolation",
    diagram_title: "CRI Container Runtime Security Boundary",
    diagram_caption: "Kubelet communicates with containerd/CRI-O over a protected Unix socket; never mount the runtime socket into Pods.",
    diagram_mermaid: `flowchart LR
    Kubelet["Kubelet"] -->|"CRI Unix Socket"| CRI["containerd / CRI-O"]
    CRI --> OCI["runc / runsc (gVisor) / Kata"]
    OCI --> Pod["Container Process"]
    HostSock["/run/containerd/containerd.sock"] -. "NEVER mount in Pod!" .-> Pod`,
    yaml_diff: {
      title: "Never Mount Container Runtime Socket in Pods",
      insecure: `volumes:
  - name: runtime-sock
    hostPath:
      path: /var/run/docker.sock # FULL NODE ROOT ESCAPE!`,
      secure: `# Avoid hostPath runtime sockets entirely.
# Use rootless build tools (Kaniko/Buildah) or dedicated CI runners.`,
    },
    key_takeaways: [
      "Kubernetes uses CRI (Container Runtime Interface) with runtimes like containerd and CRI-O.",
      "Mounting the host container runtime socket into a Pod grants immediate root-equivalent control over the node.",
    ],
  },

  "Container Networking": {
    atlas_topic_id: "network-security",
    diagram_title: "Kubernetes CNI & Pod-to-Pod Networking",
    diagram_caption: "By default, Kubernetes networking is flat (all Pods can talk to all Pods) until NetworkPolicies restrict traffic.",
    diagram_mermaid: `flowchart LR
    subgraph NodeA["Worker Node A"]
      PodA["Pod A (10.244.1.5)"] --> CNI_A["CNI Plugin"]
    end
    subgraph NodeB["Worker Node B"]
      CNI_B["CNI Plugin"] --> PodB["Pod B (10.244.2.9)"]
    end
    CNI_A <-->|"Overlay / WireGuard / eBPF"| CNI_B`,
    yaml_diff: {
      title: "Default-Deny All Ingress & Egress in Namespace",
      insecure: `# No NetworkPolicy: flat network allows all lateral movement`,
      secure: `apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: default-deny-all
  namespace: production
spec:
  podSelector: {}
  policyTypes: ["Ingress", "Egress"]`,
    },
    key_takeaways: [
      "Kubernetes networking is flat by default; any Pod can reach any other Pod across namespaces.",
      "NetworkPolicies require a CNI that implements them (e.g. Cilium, Calico) — Flannel alone does not.",
    ],
  },

  "Client Security": {
    atlas_topic_id: "rbac-identity",
    diagram_title: "Kubernetes Client Authentication & Kubeconfig Security",
    diagram_caption: "Clients authenticate via X.509 certs, OIDC tokens, or short-lived ServiceAccount tokens stored securely.",
    diagram_mermaid: `flowchart LR
    Dev["Engineer / CI"] --> KC["kubeconfig (0600 perms)"]
    KC -->|"OIDC / Short-lived Client Cert"| API["kube-apiserver"]
    API -->|"Verify CA + Expiry"| AuthZ["RBAC Check"]`,
    yaml_diff: {
      title: "Protect kubeconfig Permissions & Prefer OIDC",
      insecure: `chmod 644 ~/.kube/config # World-readable credentials!
# Static long-lived bearer tokens or cluster-admin cert`,
      secure: `chmod 600 ~/.kube/config
# Use OIDC / exec credential plugins with short-lived tokens
# and least-privilege RBAC roles`,
    },
    key_takeaways: [
      "Lock down `~/.kube/config` permissions (`chmod 600`) and never commit kubeconfigs to Git.",
      "Prefer OIDC / short-lived tokens over static bearer tokens or shared `cluster-admin` certificates.",
    ],
  },

  "Pod": {
    atlas_topic_id: "pod-security",
    diagram_title: "Hardened Kubernetes Pod Anatomy",
    diagram_caption: "Pod and container SecurityContexts control UID/GID, Linux capabilities, privilege escalation, and seccomp.",
    diagram_mermaid: `flowchart TD
    subgraph Pod["Hardened Pod"]
      SA["automountServiceAccountToken: false"]
      SC["Pod securityContext: runAsNonRoot + seccomp"]
      subgraph Ctr["Container"]
        Cap["capabilities.drop: [ALL]"]
        RO["readOnlyRootFilesystem: true"]
        Esc["allowPrivilegeEscalation: false"]
      end
    end`,
    yaml_diff: {
      title: "Harden Pod & Container SecurityContext",
      insecure: `spec:
  hostPID: true
  hostNetwork: true
  containers:
    - name: app
      securityContext:
        privileged: true`,
      secure: `spec:
  automountServiceAccountToken: false
  hostPID: false
  hostNetwork: false
  securityContext:
    runAsNonRoot: true
    seccompProfile:
      type: RuntimeDefault
  containers:
    - name: app
      securityContext:
        privileged: false
        allowPrivilegeEscalation: false
        readOnlyRootFilesystem: true
        capabilities:
          drop: ["ALL"]`,
    },
    key_takeaways: [
      "Never set `privileged: true`, `hostPID: true`, `hostIPC: true`, or `hostNetwork: true` unless strictly required.",
      "Disable `automountServiceAccountToken: false` when a Pod does not call the Kubernetes API.",
    ],
  },

  "Pod Management": {
    atlas_topic_id: "pod-security",
    diagram_title: "Pod Lifecycle & Admission Controls",
    diagram_caption: "Pods are validated at creation time by PSA and admission webhooks before scheduling onto nodes.",
    diagram_mermaid: `flowchart LR
    Deploy["Deployment / Controller"] --> API["kube-apiserver"]
    API --> PSA{"Pod Security Admission"}
    PSA -->|Compliant| Sched["kube-scheduler"]
    PSA -->|Violation| Deny["Rejected"]
    Sched --> Kubelet["Kubelet Starts Pod"]`,
    yaml_diff: {
      title: "Enforce Restricted Pod Security on Namespace",
      insecure: `apiVersion: v1
kind: Namespace
metadata:
  name: payments`,
      secure: `apiVersion: v1
kind: Namespace
metadata:
  name: payments
  labels:
    pod-security.kubernetes.io/enforce: restricted
    pod-security.kubernetes.io/warn: restricted`,
    },
    key_takeaways: [
      "Pod Security Admission validates Pods when created or updated in labeled namespaces.",
      "Use Deployments/ReplicaSets with immutable images and resource limits for resilient workloads.",
    ],
  },

  "Storage": {
    atlas_topic_id: "control-plane",
    diagram_title: "Kubernetes Volume & Storage Security",
    diagram_caption: "Avoid hostPath volumes; use encrypted PersistentVolumes, fsGroup scoping, and readOnly mounts.",
    diagram_mermaid: `flowchart LR
    Pod["Pod (fsGroup: 2000)"] -->|"readOnly: true / PVC"| PVC["PersistentVolumeClaim"]
    PVC --> SC["StorageClass (Encrypted)"]
    SC --> CloudVol[("Encrypted Cloud Block/File Volume")]
    HostFS["Host Filesystem (/etc, /)"] -. "Avoid hostPath!" .-> Pod`,
    yaml_diff: {
      title: "Replace Dangerous hostPath with Scoped PVC / emptyDir",
      insecure: `volumes:
  - name: data
    hostPath:
      path: /etc`,
      secure: `volumes:
  - name: cache
    emptyDir:
      sizeLimit: 256Mi
volumeMounts:
  - name: cache
    mountPath: /tmp/cache`,
    },
    key_takeaways: [
      "`hostPath` volumes expose the underlying node filesystem and are blocked by Baseline & Restricted PSS.",
      "Mount ConfigMaps and Secrets `readOnly: true` and encrypt PersistentVolumes at rest.",
    ],
  },

  "Pod Security Standards": {
    atlas_topic_id: "pod-security",
    diagram_title: "Pod Security Standards (PSS): 3 Cumulative Profiles",
    diagram_caption: "PSS replaced deprecated PodSecurityPolicy (PSP) with three clear tiers: Privileged, Baseline, and Restricted.",
    diagram_mermaid: `flowchart TD
    Priv["Privileged (Unrestricted - System Workloads)"] --> Base["Baseline (Blocks Known Privilege Escalations)"]
    Base --> Rest["Restricted (Hardened Best Practices: Non-Root, Drop ALL, Seccomp)"]`,
    yaml_diff: {
      title: "Restricted-Compliant Pod Spec",
      insecure: `# Violates Restricted PSS: may run as root, missing seccomp & drop ALL
containers:
  - name: app
    image: nginx:1.27`,
      secure: `securityContext:
  runAsNonRoot: true
  seccompProfile:
    type: RuntimeDefault
containers:
  - name: app
    image: nginxinc/nginx-unprivileged:1.27
    securityContext:
      allowPrivilegeEscalation: false
      capabilities:
        drop: ["ALL"]`,
    },
    key_takeaways: [
      "PodSecurityPolicy (PSP) was deprecated in v1.21 and removed in v1.25; replaced by PSS + PSA.",
      "Privileged = wide open; Baseline = prevents known escalations (no hostPath/privileged/hostNetwork); Restricted = non-root + drop ALL + RuntimeDefault seccomp + allowPrivilegeEscalation: false.",
    ],
  },

  "Pod Security Admissions": {
    atlas_topic_id: "pod-security",
    diagram_title: "Pod Security Admission (PSA) Modes & Namespace Labels",
    diagram_caption: "PSA enforces PSS per namespace using three independent modes: enforce (reject), audit (log), and warn (CLI warning).",
    diagram_mermaid: `flowchart LR
    Pod["Create Pod Request"] --> PSA{"PodSecurity Admission Controller"}
    NS["Namespace Labels"] --> PSA
    PSA -->|"enforce: restricted"| Reject["Reject Non-Compliant Pod"]
    PSA -->|"audit: restricted"| Log["Record Audit Annotation (Allow)"]
    PSA -->|"warn: restricted"| Warn["Show User Warning (Allow)"]`,
    yaml_diff: {
      title: "Apply PSA Namespace Labels (Enforce + Audit + Warn)",
      insecure: `apiVersion: v1
kind: Namespace
metadata:
  name: prod-app`,
      secure: `apiVersion: v1
kind: Namespace
metadata:
  name: prod-app
  labels:
    pod-security.kubernetes.io/enforce: baseline
    pod-security.kubernetes.io/enforce-version: latest
    pod-security.kubernetes.io/audit: restricted
    pod-security.kubernetes.io/warn: restricted`,
    },
    key_takeaways: [
      "PSA is built into `kube-apiserver` (`PodSecurity` admission plugin) and configured via namespace labels.",
      "Three modes can be combined simultaneously: `enforce`, `audit`, and `warn` (each with one level: privileged, baseline, or restricted).",
      "PSA validates Pods on creation/update; existing running Pods are not terminated when labels are added.",
    ],
  },

  "Authentication": {
    atlas_topic_id: "api-pipeline",
    diagram_title: "Kubernetes Authentication (AuthN) Mechanisms",
    diagram_caption: "Kubernetes does not manage normal human user objects; it verifies identity via X.509 certs, OIDC, Webhooks, or ServiceAccount JWTs.",
    diagram_mermaid: `flowchart LR
    User["Human User"] -->|X.509 Cert / OIDC| AuthN["API Server Authenticators"]
    Pod["Pod Workload"] -->|Projected SA JWT| AuthN
    AuthN -->|Verified Identity| AuthZ["Authorization (RBAC)"]
    AuthN -.->|Invalid| E401["401 Unauthorized"]`,
    yaml_diff: {
      title: "Use Bound, Short-Lived Projected ServiceAccount Tokens",
      insecure: `# Legacy static Secret-based ServiceAccount token (never expires!)`,
      secure: `volumes:
  - name: api-token
    projected:
      sources:
        - serviceAccountToken:
            path: token
            expirationSeconds: 3600
            audience: api`,
    },
    key_takeaways: [
      "401 Unauthorized = Authentication failed; 403 Forbidden = Authorization failed.",
      "Kubernetes has no `User` API resource — human users are managed externally (X.509 CN/O, OIDC, Webhook).",
      "Workloads authenticate using short-lived, audience-bound ServiceAccount JWTs (TokenRequest API).",
    ],
  },

  "Authorization": {
    atlas_topic_id: "rbac-identity",
    diagram_title: "RBAC Authorization Model (Additive Only)",
    diagram_caption: "RBAC is purely additive (deny by default, no deny rules). Bindings link Subjects to Roles or ClusterRoles.",
    diagram_mermaid: `flowchart LR
    Subj["Subject (User / Group / ServiceAccount)"] --> RB["RoleBinding (Namespaced)"]
    Subj --> CRB["ClusterRoleBinding (Cluster-Wide)"]
    RB --> Role["Role (Namespaced Resources)"]
    RB --> CR1["ClusterRole (Scoped to 1 Namespace!)"]
    CRB --> CR2["ClusterRole (All Namespaces + Cluster Resources)"]`,
    yaml_diff: {
      title: "Least-Privilege Role vs. Overprivileged Wildcard",
      insecure: `rules:
  - apiGroups: ["*"]
    resources: ["*"]
    verbs: ["*"] # Dangerous wildcard!`,
      secure: `apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  namespace: payments
  name: pod-reader
rules:
  - apiGroups: [""]
    resources: ["pods"]
    verbs: ["get", "list", "watch"]`,
    },
    key_takeaways: [
      "RBAC is strictly additive — there are NO explicit `deny` rules in Kubernetes RBAC.",
      "A `RoleBinding` referencing a `ClusterRole` grants those permissions ONLY inside the RoleBinding's namespace.",
      "Use `kubectl auth can-i <verb> <resource> --as=<user>` to verify effective RBAC permissions.",
    ],
  },

  "Secrets": {
    atlas_topic_id: "control-plane",
    diagram_title: "Kubernetes Secrets Lifecycle & Protection",
    diagram_caption: "Secrets are base64-encoded by default; protect them with etcd encryption, strict RBAC, and external secret stores.",
    diagram_mermaid: `flowchart LR
    Vault["External KMS / Vault"] -->|"CSI Driver / ESO"| Pod["Pod (tmpfs Volume Mount)"]
    API["kube-apiserver"] -->|"EncryptionConfiguration"| Etcd[("etcd (Encrypted at Rest)")]
    RBAC["Strict RBAC (No list/watch secrets)"] --> API
    Env["Env Vars (Risk: Logs/Crash Dumps)"] -. "Prefer Volume Mounts" .-> Pod`,
    yaml_diff: {
      title: "Mount Secrets as Read-Only tmpfs Volume Instead of Env Vars",
      insecure: `env:
  - name: DB_PASSWORD
    valueFrom:
      secretKeyRef:
        name: db-creds
        key: password`,
      secure: `volumeMounts:
  - name: db-creds
    mountPath: /etc/secrets
    readOnly: true
volumes:
  - name: db-creds
    secret:
      secretName: db-creds`,
    },
    key_takeaways: [
      "Base64 is encoding, NOT encryption — enable `EncryptionConfiguration` on `kube-apiserver` for encryption at rest.",
      "Prefer read-only volume mounts (in-memory tmpfs) over environment variables so secrets don't leak in logs.",
      "Restrict RBAC `get`/`list`/`watch` on `secrets` tightly — anyone with `list secrets` can read every secret in the namespace.",
    ],
  },

  "Network Policy": {
    atlas_topic_id: "network-security",
    diagram_title: "Kubernetes NetworkPolicy L3/L4 Traffic Filtering",
    diagram_caption: "NetworkPolicies are additive allow-lists evaluated by the CNI plugin on selected Pods.",
    diagram_mermaid: `flowchart LR
    Web["Pod: app=frontend"] -->|"TCP 8080 (Allowed)"| NetPol{"NetworkPolicy (app=api)"}
    NetPol --> API["Pod: app=api"]
    Other["Pod: app=untrusted"] -. "Blocked (Implicit Deny)" .-> NetPol
    API -->|"TCP 5432"| DB["Pod: app=postgres"]`,
    yaml_diff: {
      title: "Allow Only Frontend Pods on Port 8080",
      insecure: `# No NetworkPolicy: any Pod in any namespace can hit port 8080`,
      secure: `apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: api-allow-frontend
  namespace: prod
spec:
  podSelector:
    matchLabels:
      app: api
  policyTypes: ["Ingress"]
  ingress:
    - from:
        - podSelector:
            matchLabels:
              app: frontend
      ports:
        - protocol: TCP
          port: 8080`,
    },
    key_takeaways: [
      "Once ANY NetworkPolicy selects a Pod for `Ingress` or `Egress`, all non-matching traffic in that direction is denied.",
      "Watch the YAML dash (`-`): two items under `from:` is OR; `namespaceSelector` + `podSelector` in the SAME list item is AND.",
      "NetworkPolicies operate at L3/L4 (IP/CIDR/Port); L7 (HTTP path/method) requires a Service Mesh or Cilium L7 policy.",
    ],
  },

  "Network Isolation and Segmentation": {
    atlas_topic_id: "network-security",
    diagram_title: "Multi-Layer Network Segmentation in Kubernetes",
    diagram_caption: "Combine Namespace isolation, default-deny NetworkPolicies, and mTLS Service Mesh for zero-trust.",
    diagram_mermaid: `flowchart TD
    Ingress["Ingress / Gateway (TLS)"] --> DMZ["Namespace: frontend"]
    DMZ -->|"NetworkPolicy + mTLS"| App["Namespace: backend"]
    App -->|"NetworkPolicy + mTLS"| Data["Namespace: database"]`,
    yaml_diff: {
      title: "Default-Deny Namespace Baseline",
      insecure: `# All namespaces share unrestricted pod-to-pod reachability`,
      secure: `apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: deny-all-ingress
spec:
  podSelector: {}
  policyTypes: ["Ingress"]`,
    },
    key_takeaways: [
      "Start every sensitive namespace with a default-deny NetworkPolicy (`podSelector: {}`), then open explicit allow rules.",
    ],
  },

  "Audit Logging": {
    atlas_topic_id: "api-pipeline",
    diagram_title: "Kubernetes Audit Logging Stages & Levels",
    diagram_caption: "Audit policies record API requests at 4 levels (None, Metadata, Request, RequestResponse) across lifecycle stages.",
    diagram_mermaid: `flowchart LR
    Req["API Request"] --> S1["RequestReceived"]
    S1 --> S2["ResponseStarted"]
    S2 --> S3["ResponseComplete / Panic"]
    Policy["Audit Policy Rules (First Match Wins)"] --> S1
    S3 --> Backend["Log File / Webhook -> SIEM"]`,
    yaml_diff: {
      title: "Audit Policy: Metadata for Secrets, RequestResponse for RBAC",
      insecure: `# Never log RequestResponse on Secrets (leaks secret payloads into logs!)
rules:
  - level: RequestResponse
    resources: [{ group: "", resources: ["secrets"] }]`,
      secure: `apiVersion: audit.k8s.io/v1
kind: Policy
rules:
  - level: Metadata
    resources:
      - group: ""
        resources: ["secrets", "configmaps"]
  - level: RequestResponse
    resources:
      - group: "rbac.authorization.k8s.io"
        resources: ["roles", "rolebindings", "clusterrolebindings"]`,
    },
    key_takeaways: [
      "4 Audit Levels: `None`, `Metadata` (headers/user/timestamp), `Request` (+ body), `RequestResponse` (+ response body).",
      "Always log `secrets` at `Metadata` level (never `Request`/`RequestResponse`) so secret values don't leak into audit logs!",
      "First matching rule in the Audit Policy wins.",
    ],
  },

  "Auditing": {
    atlas_topic_id: "api-pipeline",
    diagram_title: "Kubernetes Audit Pipeline to SIEM",
    diagram_caption: "API server audit logs provide a chronological record of who did what, when, and from where.",
    diagram_mermaid: `flowchart LR
    API["kube-apiserver"] -->|"--audit-policy-file"| Filter["Audit Policy"]
    Filter --> Log["JSON Audit Log / Webhook"]
    Log --> SIEM["SIEM / Alerting (Falco / Splunk)"]`,
    yaml_diff: {
      title: "Enable Audit Logging on kube-apiserver",
      insecure: `# No --audit-policy-file configured: zero API forensic trail`,
      secure: `kube-apiserver \\
  --audit-policy-file=/etc/kubernetes/audit-policy.yaml \\
  --audit-log-path=/var/log/kubernetes/audit.log \\
  --audit-log-maxage=30 \\
  --audit-log-maxbackup=10`,
    },
    key_takeaways: [
      "Audit logs answer: What happened? When? Who initiated it? On what resource? What was the outcome?",
    ],
  },

  "Image Security": {
    atlas_topic_id: "supply-chain",
    diagram_title: "Container Image Hardening & Admission Verification",
    diagram_caption: "Scan images for CVEs, remove unnecessary binaries, and enforce trusted registries at admission.",
    diagram_mermaid: `flowchart LR
    Base["Distroless Base"] --> Scan["Trivy / Grype Scan"]
    Scan --> Sign["Cosign Signature"]
    Sign --> Admission{"ImagePolicyWebhook / Kyverno"}
    Admission -->|Trusted| Run["Run Pod"]`,
    yaml_diff: {
      title: "Use Distroless Non-Root Base Image",
      insecure: `FROM ubuntu:latest
RUN apt-get update && apt-get install -y curl
USER root`,
      secure: `FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=builder /app/server /server
USER 65532:65532
ENTRYPOINT ["/server"]`,
    },
    key_takeaways: [
      "Distroless images omit shells and package managers, severely limiting post-exploitation attacker tools.",
    ],
  },

  "Resource Management and Isolation": {
    atlas_topic_id: "pod-security",
    diagram_title: "ResourceQuotas & LimitRanges Prevent Resource Starvation DoS",
    diagram_caption: "cgroups enforce container CPU/memory limits; ResourceQuotas cap total namespace consumption.",
    diagram_mermaid: `flowchart LR
    Pod["Pod Request/Limits"] --> LR["LimitRange (Default/Max per Pod)"]
    LR --> RQ["ResourceQuota (Total per Namespace)"]
    RQ --> CG["Linux cgroups (Host Protection)"]`,
    yaml_diff: {
      title: "Set CPU & Memory Requests/Limits on Containers",
      insecure: `containers:
  - name: app
    image: app:1.0 # Unbounded: can OOM-kill other pods on node!`,
      secure: `containers:
  - name: app
    image: app:1.0
    resources:
      requests:
        cpu: "100m"
        memory: "128Mi"
      limits:
        cpu: "500m"
        memory: "256Mi"`,
    },
    key_takeaways: [
      "`ResourceQuota` caps aggregate namespace usage; `LimitRange` enforces per-Pod/Container defaults and bounds.",
    ],
  },

  "Kubernetes Trust Boundaries and Data Flow": {
    atlas_topic_id: "threat-model",
    diagram_title: "Kubernetes Trust Boundaries & Data Flows",
    diagram_caption: "Trust boundaries separate External Clients, Control Plane, Worker Nodes, and individual Pods/Namespaces.",
    diagram_mermaid: `flowchart LR
    Ext["External Users"] -->|"Boundary 1: TLS/AuthN"| CP["Control Plane (API + etcd)"]
    CP -->|"Boundary 2: Node AuthZ"| Node["Worker Node (Kubelet)"]
    Node -->|"Boundary 3: Namespaces/Seccomp"| Pod["Pod Workload"]
    Pod -. "Boundary 4: NetworkPolicy" .-> Pod2["Other Namespace Pod"]`,
    yaml_diff: {
      title: "Enforce Trust Boundary with NodeRestriction + PSA",
      insecure: `# Weak boundaries: anonymous kubelet, no PSA, flat network`,
      secure: `# Enforce every boundary:
# 1. API: --anonymous-auth=false --authorization-mode=Node,RBAC
# 2. Admission: --enable-admission-plugins=NodeRestriction,PodSecurity
# 3. Network: Default-deny NetworkPolicies per namespace`,
    },
    key_takeaways: [
      "A trust boundary is where data crosses between components with different privilege levels.",
      "Always authenticate, authorize, and encrypt traffic crossing trust boundaries.",
    ],
  },

  "Privilege Escalation": {
    atlas_topic_id: "threat-model",
    diagram_title: "Kubernetes Privilege Escalation Attack Paths",
    diagram_caption: "Attackers escalate from a compromised Pod via privileged containers, hostPath, overly broad RBAC, or SAs.",
    diagram_mermaid: `flowchart LR
    Comp["Compromised App"] --> Path1["Privileged / hostPath -> Node Root"]
    Comp --> Path2["Overprivileged SA Token -> RBAC Create Pod/Exec"]
    Path1 --> Takeover["Cluster Compromise"]
    Path2 --> Takeover
    Def["Defenses: Restricted PSA + Drop ALL + Least-Privilege RBAC"] -.->|Blocks| Takeover`,
    yaml_diff: {
      title: "Block Privilege Escalation in Container SecurityContext",
      insecure: `securityContext:
  privileged: true
  allowPrivilegeEscalation: true`,
      secure: `securityContext:
  privileged: false
  allowPrivilegeEscalation: false
  runAsNonRoot: true
  capabilities:
    drop: ["ALL"]`,
    },
    key_takeaways: [
      "`allowPrivilegeEscalation: false` sets Linux `no_new_privs`, blocking setuid/setgid binary escalation.",
      "RBAC permissions like `pods/exec`, `secrets`, `roles/escalate`, or `pods create` are common escalation paths.",
    ],
  },

  "Access to Sensitive Data": {
    atlas_topic_id: "threat-model",
    diagram_title: "Sensitive Data Exposure Vectors in Kubernetes",
    diagram_caption: "Secrets can leak via unencrypted etcd, overly broad RBAC, pod env vars, audit logs, or container images.",
    diagram_mermaid: `flowchart TD
    Secrets["Sensitive Data (Keys / Creds)"] --> V1["etcd Unencrypted -> Fix: KMS/AES Encryption"]
    Secrets --> V2["RBAC Wildcard -> Fix: Least-Privilege Role"]
    Secrets --> V3["Cloud IMDS -> Fix: Egress NetworkPolicy"]
    Secrets --> V4["Baked in Image -> Fix: Runtime Secret Injection"]`,
    yaml_diff: {
      title: "Prevent Secret Leakage in Pod Specs",
      insecure: `env:
  - name: API_KEY
    value: "sk-live-hardcoded-secret" # Plaintext in Git & etcd!`,
      secure: `volumeMounts:
  - name: api-key
    mountPath: /run/secrets
    readOnly: true
volumes:
  - name: api-key
    secret:
      secretName: api-key-secret`,
    },
    key_takeaways: [
      "Never hardcode credentials in manifests, ConfigMaps, or container images.",
      "Combine etcd encryption at rest, tight Secret RBAC, and `Metadata`-level audit logging.",
    ],
  },

  "Malicious Code Execution and Compromised Applications in Containers": {
    atlas_topic_id: "threat-model",
    diagram_title: "Containing Malicious Code Execution Inside a Container",
    diagram_caption: "Immutable filesystems, dropped capabilities, seccomp, and Falco runtime detection contain compromised apps.",
    diagram_mermaid: `flowchart LR
    RCE["App Vulnerability (RCE)"] --> C1{"readOnlyRootFilesystem?"}
    C1 -->|Yes| B1["Cannot Drop Malware Binary"]
    RCE --> C2{"Seccomp + Non-Root?"}
    C2 -->|Yes| B2["Blocks Kernel Exploits"]
    RCE --> Falco["Falco Runtime eBPF Alert"]`,
    yaml_diff: {
      title: "Lock Down Container Filesystem & Syscalls",
      insecure: `securityContext:
  readOnlyRootFilesystem: false`,
      secure: `securityContext:
  readOnlyRootFilesystem: true
  runAsNonRoot: true
  allowPrivilegeEscalation: false
  seccompProfile:
    type: RuntimeDefault`,
    },
    key_takeaways: [
      "Runtime threat detection (e.g., Falco via eBPF) catches unexpected shells, sensitive file reads, and outbound connections.",
      "Read-only root filesystems prevent attackers from modifying binaries or persisting scripts in the container.",
    ],
  },

  "Persistence": {
    atlas_topic_id: "threat-model",
    diagram_title: "Attacker Persistence Techniques in Kubernetes",
    diagram_caption: "Attackers maintain persistence via rogue DaemonSets, CronJobs, Static Pods, or backdoor Admission Webhooks.",
    diagram_mermaid: `flowchart TD
    Attacker["Compromised Admin / Node"] --> P1["Rogue CronJob / DaemonSet"]
    Attacker --> P2["Static Pod in /etc/kubernetes/manifests"]
    Attacker --> P3["Malicious MutatingWebhookConfiguration"]
    Attacker --> P4["Backdoor ClusterRoleBinding"]
    Def["GitOps Drift Detection + Audit Alerts"] -.->|Detects| P1`,
    yaml_diff: {
      title: "Detect Persistence via Audit Policy on High-Risk Objects",
      insecure: `# Unmonitored creation of DaemonSets, CronJobs, and Webhooks`,
      secure: `apiVersion: audit.k8s.io/v1
kind: Policy
rules:
  - level: RequestResponse
    resources:
      - group: "admissionregistration.k8s.io"
        resources: ["mutatingwebhookconfigurations", "validatingwebhookconfigurations"]
      - group: "apps"
        resources: ["daemonsets"]`,
    },
    key_takeaways: [
      "Watch for persistence in Static Pods (`/etc/kubernetes/manifests`), CronJobs, DaemonSets, and MutatingWebhooks.",
    ],
  },

  "Attacker on the Network": {
    atlas_topic_id: "threat-model",
    diagram_title: "Defending Against Network Attackers & MitM",
    diagram_caption: "Enforce TLS/mTLS for all control-plane and service-to-service traffic and segment with NetworkPolicies.",
    diagram_mermaid: `flowchart LR
    MitM["Attacker on Network"] -. "Blocked by mTLS" .-> Link["Service A <==> Service B"]
    MitM -. "Blocked by NetworkPolicy" .-> Pod["Internal Pod"]
    API["kube-apiserver (TLS 1.3)"] --> Etcd[("etcd (mTLS)")]`,
    yaml_diff: {
      title: "Enforce Strict mTLS in Service Mesh (Istio PeerAuthentication)",
      insecure: `spec:
  mtls:
    mode: PERMISSIVE # Allows plaintext fallback!`,
      secure: `apiVersion: security.istio.io/v1
kind: PeerAuthentication
metadata:
  name: default
  namespace: production
spec:
  mtls:
    mode: STRICT`,
    },
    key_takeaways: [
      "Always enforce mTLS (`STRICT` mode in service mesh) and TLS on all Kubernetes control plane components.",
    ],
  },

  "Denial of Service": {
    atlas_topic_id: "threat-model",
    diagram_title: "Mitigating Kubernetes Denial of Service (DoS)",
    diagram_caption: "Protect cluster availability with API Priority & Fairness, ResourceQuotas, LimitRanges, and NetworkPolicies.",
    diagram_mermaid: `flowchart LR
    Flood["Resource / API Flood"] --> APF["API Priority & Fairness (APF)"]
    Flood --> RQ["ResourceQuota & LimitRange"]
    Flood --> HPA["PodDisruptionBudget & Limits"]
    APF --> Healthy["Stable Control Plane"]`,
    yaml_diff: {
      title: "Namespace ResourceQuota to Prevent Cluster Exhaustion",
      insecure: `# No quota: a single runaway Deployment can exhaust all cluster CPU/RAM`,
      secure: `apiVersion: v1
kind: ResourceQuota
metadata:
  name: team-quota
  namespace: team-a
spec:
  hard:
    pods: "20"
    requests.cpu: "4"
    limits.memory: "8Gi"`,
    },
    key_takeaways: [
      "API Priority and Fairness (APF) protects `kube-apiserver` from request floods.",
      "ResourceQuotas and LimitRanges prevent noisy-neighbor CPU/memory/PID exhaustion.",
    ],
  },

  "Observability": {
    atlas_topic_id: "compliance",
    diagram_title: "Kubernetes Security Observability Stack",
    diagram_caption: "Combine Audit Logs, eBPF runtime detection (Falco/Tetragon), Prometheus metrics, and distributed tracing.",
    diagram_mermaid: `flowchart LR
    Pods["Pods & Kernel (eBPF)"] --> Falco["Runtime Detection (Falco)"]
    API["kube-apiserver"] --> Audit["Audit Logs"]
    Nodes["Nodes & Components"] --> Metrics["Metrics (Prometheus)"]
    Falco --> SIEM["Central SIEM & Alerting"]
    Audit --> SIEM
    Metrics --> SIEM`,
    yaml_diff: {
      title: "Example Falco Runtime Rule for Shell Spawn in Container",
      insecure: `# No runtime monitoring: attacker runs /bin/sh inside pod undetected`,
      secure: `- rule: Terminal shell in container
  desc: Detect an interactive shell spawned inside a container
  condition: >
    spawned_process and container and
    proc.name in (bash, sh, zsh, ash)
  output: "Shell spawned in container (pod=%k8s.pod.name ns=%k8s.ns.name)"
  priority: WARNING`,
    },
    key_takeaways: [
      "Three pillars of observability: Logs, Metrics, and Traces — plus eBPF syscall monitoring for runtime security.",
      "Ship logs off-node immediately so an attacker who compromises a node cannot erase their tracks.",
    ],
  },

  "PKI": {
    atlas_topic_id: "control-plane",
    diagram_title: "Kubernetes PKI & Certificate Authority Hierarchy",
    diagram_caption: "Kubernetes relies on X.509 certificates signed by cluster CAs for mutual TLS between every control-plane component.",
    diagram_mermaid: `flowchart TD
    CA["Kubernetes Root CA (/etc/kubernetes/pki/ca.crt)"] --> API["apiserver.crt"]
    CA --> Kubelet["kubelet-client.crt"]
    CA --> Admin["admin.crt (O=system:masters)"]
    EtcdCA["etcd CA"] --> EtcdCert["etcd server & peer certs"]
    FPCA["front-proxy CA"] --> Agg["Aggregation Layer"]`,
    yaml_diff: {
      title: "Inspect & Rotate Cluster Certificates with kubeadm",
      insecure: `# Letting certificates expire causes total control-plane outage`,
      secure: `# Check certificate expiration dates
kubeadm certs check-expiration
# Renew all control-plane certificates
kubeadm certs renew all`,
    },
    key_takeaways: [
      "Kubernetes uses separate CAs for the main cluster, etcd, and front-proxy aggregation.",
      "Never leave private keys (`ca.key`) with broad file permissions; rotate certificates before expiration.",
    ],
  },

  "Service Mesh": {
    atlas_topic_id: "network-security",
    diagram_title: "Service Mesh Sidecar / Ambient mTLS Architecture",
    diagram_caption: "A Service Mesh (Istio/Linkerd/Cilium) automates mTLS encryption, SPIFFE workload identity, and L7 AuthorizationPolicies.",
    diagram_mermaid: `flowchart LR
    subgraph PodA["Pod A"]
      AppA["App A"] --> ProxyA["Envoy Proxy"]
    end
    subgraph PodB["Pod B"]
      ProxyB["Envoy Proxy"] --> AppB["App B"]
    end
    CP["Mesh Control Plane (CA / Policies)"] -.->|"SPIFFE X.509 Certs"| ProxyA
    CP -.->|"SPIFFE X.509 Certs"| ProxyB
    ProxyA <-->|"Strict mTLS + L7 Policy"| ProxyB`,
    yaml_diff: {
      title: "L7 Service Mesh AuthorizationPolicy",
      insecure: `# L3/L4 NetworkPolicy allows ALL HTTP methods on port 8080`,
      secure: `apiVersion: security.istio.io/v1
kind: AuthorizationPolicy
metadata:
  name: allow-get-only
  namespace: prod
spec:
  selector:
    matchLabels:
      app: orders
  rules:
    - to:
        - operation:
            methods: ["GET"]
            paths: ["/api/v1/orders/*"]`,
    },
    key_takeaways: [
      "Service Mesh provides automatic mTLS, SPIFFE/SPIRE cryptographic workload identities, and L7 traffic policies.",
      "Complement L3/L4 NetworkPolicies with L7 Service Mesh policies for defense in depth.",
    ],
  },

  "Supply Chain Security": {
    atlas_topic_id: "supply-chain",
    diagram_title: "SLSA / Software Supply Chain Security Pipeline",
    diagram_caption: "Protect every step from source commit to cluster deployment with SBOMs, provenance attestations, and admission verification.",
    diagram_mermaid: `flowchart LR
    Git["Signed Commit"] --> CI["Hardened CI (SLSA Provenance)"]
    CI --> SBOM["Generate SBOM (SPDX/CycloneDX)"]
    SBOM --> Sign["Cosign Sign + Rekor Log"]
    Sign --> Verify{"Admission Policy (Kyverno/OPA)"}
    Verify -->|Valid Attestation| Cluster["Deploy to Cluster"]`,
    yaml_diff: {
      title: "Verify Signed Images with Kyverno Policy",
      insecure: `# Cluster pulls any unverified image from public registries`,
      secure: `apiVersion: kyverno.io/v1
kind: ClusterPolicy
metadata:
  name: verify-image-signatures
spec:
  validationFailureAction: Enforce
  rules:
    - name: check-cosign
      match:
        any:
          - resources: { kinds: ["Pod"] }
      verifyImages:
        - imageReferences: ["registry.corp.io/*"]
          attestors:
            - entries:
                - keys: { publicKeys: "-----BEGIN PUBLIC KEY-----..." }`,
    },
    key_takeaways: [
      "SBOM (Software Bill of Materials) in SPDX or CycloneDX lists all components inside an artifact.",
      "SLSA (Supply-chain Levels for Software Artifacts) defines build integrity and provenance levels.",
    ],
  },

  "Connectivity": {
    atlas_topic_id: "network-security",
    diagram_title: "Secure Cluster Connectivity & Ingress TLS",
    diagram_caption: "Terminate external TLS at Ingress/Gateway API and protect internal east-west traffic with mTLS.",
    diagram_mermaid: `flowchart LR
    Client["Client"] -->|"HTTPS TLS 1.3"| GW["Ingress / Gateway API"]
    GW -->|"mTLS"| Svc["Internal Service"]
    Svc --> Pod["Backend Pod"]`,
    yaml_diff: {
      title: "Enforce TLS Termination on Kubernetes Ingress",
      insecure: `spec:
  rules:
    - host: api.example.com # Plaintext HTTP only!`,
      secure: `spec:
  tls:
    - hosts: ["api.example.com"]
      secretName: api-tls-cert
  rules:
    - host: api.example.com`,
    },
    key_takeaways: [
      "Always enforce TLS for Ingress/Gateway traffic and restrict control-plane API access to private networks or bastion/VPN.",
    ],
  },

  "Kubernetes Configuration": {
    atlas_topic_id: "control-plane",
    diagram_title: "Declarative Kubernetes Configuration Hardening",
    diagram_caption: "Validate manifests in CI (kube-linter/Checkov) and at admission before they reach etcd.",
    diagram_mermaid: `flowchart LR
    YAML["K8s Manifests"] --> Lint["Static Scan (Checkov / Kubescape)"]
    Lint --> GitOps["GitOps Controller"]
    GitOps --> Adm["Admission Controller"]
    Adm --> Cluster["Hardened Cluster State"]`,
    yaml_diff: {
      title: "Static Manifest Validation in CI",
      insecure: `# Applying unreviewed YAML directly with kubectl apply`,
      secure: `# Scan manifests before deployment
kubescape scan framework nsa ./manifests/
kube-linter lint ./manifests/`,
    },
    key_takeaways: [
      "Shift-left IaC/manifest scanning catches misconfigurations before they ever reach the cluster.",
    ],
  },

  "Compliance Frameworks": {
    atlas_topic_id: "compliance",
    diagram_title: "Compliance Frameworks for Kubernetes Workloads",
    diagram_caption: "Map regulatory requirements (PCI-DSS, HIPAA, SOC 2, GDPR, NIST 800-53) to concrete Kubernetes technical controls.",
    diagram_mermaid: `flowchart TD
    Reg["Compliance: PCI-DSS / HIPAA / SOC2 / NIST"] --> Auth["Access Control -> RBAC + OIDC"]
    Reg --> Enc["Data Protection -> TLS + etcd KMS"]
    Reg --> Aud["Accountability -> Audit Logs + SIEM"]
    Reg --> Net["Segmentation -> NetworkPolicies"]`,
    yaml_diff: {
      title: "Policy-as-Code Compliance Enforcement",
      insecure: `# Annual spreadsheet audits miss configuration drift`,
      secure: `# Continuous compliance via OPA Gatekeeper / Kyverno + kube-bench
# Automatically blocks non-compliant pods & generates audit evidence`,
    },
    key_takeaways: [
      "Compliance frameworks (CIS, NIST, PCI-DSS, SOC 2, HIPAA) map to RBAC, encryption, segmentation, and audit logging.",
      "Policy-as-code enables continuous compliance rather than point-in-time manual audits.",
    ],
  },

  "Threat Modelling Frameworks": {
    atlas_topic_id: "threat-model",
    diagram_title: "STRIDE & MITRE ATT&CK Threat Modeling for Kubernetes",
    diagram_caption: "STRIDE classifies threats systematically; MITRE ATT&CK for Containers maps real-world adversary tactics.",
    diagram_mermaid: `flowchart TD
    TM["Threat Modeling"] --> STRIDE["STRIDE: Spoofing, Tampering, Repudiation, Info Disclosure, DoS, Elevation"]
    TM --> MITRE["MITRE ATT&CK for Containers"]
    STRIDE --> Mit["Mapped K8s Controls (RBAC, TLS, Audit, Quotas, PSA)"]
    MITRE --> Detect["Runtime Detection & Hardening"]`,
    yaml_diff: {
      title: "Mapping STRIDE Threats to Kubernetes Defenses",
      insecure: `# Ad-hoc security without modeling trust boundaries & threats`,
      secure: `# STRIDE -> Kubernetes Defense Mapping:
# Spoofing         -> X.509 mTLS, OIDC, Bound SA Tokens
# Tampering        -> Image Signing (Cosign), ReadOnlyRootFS
# Repudiation      -> kube-apiserver Audit Logging
# Info Disclosure  -> etcd Encryption, NetworkPolicies
# DoS              -> ResourceQuotas, LimitRanges, APF
# Elevation        -> Restricted PSA, Least-Privilege RBAC`,
    },
    key_takeaways: [
      "STRIDE = Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege.",
      "Threat modeling happens early in design and continuously as architecture evolves.",
    ],
  },

  "Supply Chain Compliance": {
    atlas_topic_id: "supply-chain",
    diagram_title: "Supply Chain Compliance: SBOM, Attestations & Provenance",
    diagram_caption: "Verify artifact provenance (SLSA/in-toto) and maintain machine-readable SBOMs (SPDX/CycloneDX).",
    diagram_mermaid: `flowchart LR
    Build["Reproducible Build"] --> SBOM["SBOM (SPDX / CycloneDX)"]
    Build --> Prov["SLSA / in-toto Provenance"]
    SBOM --> Policy["Compliance Gate"]
    Prov --> Policy
    Policy --> Prod["Approved Production Artifact"]`,
    yaml_diff: {
      title: "Generate & Attach SBOM + Attestation with Syft & Cosign",
      insecure: `# Deploying opaque third-party images with unknown dependencies`,
      secure: `# Generate SPDX SBOM and sign provenance attestation
syft registry.corp.io/app:v1 -o spdx-json > sbom.spdx.json
cosign attest --predicate sbom.spdx.json --type spdxjson registry.corp.io/app@sha256:...`,
    },
    key_takeaways: [
      "SBOM standards: SPDX (Linux Foundation) and CycloneDX (OWASP).",
      "Provenance attestations cryptographically prove how, where, and from what source an image was built.",
    ],
  },

  "Automation and Tooling": {
    atlas_topic_id: "compliance",
    diagram_title: "Kubernetes Security Automation & Policy-as-Code",
    diagram_caption: "Automate compliance and vulnerability checks across CI/CD, Admission Control, and Runtime.",
    diagram_mermaid: `flowchart LR
    CI["CI/CD: Trivy + Checkov"] --> Adm["Admission: OPA Gatekeeper / Kyverno"]
    Adm --> Bench["Cluster Audit: kube-bench / Kubescape"]
    Bench --> RT["Runtime: Falco / Tetragon"]`,
    yaml_diff: {
      title: "Automated Admission Policy (OPA / Kyverno)",
      insecure: `# Manual PR reviews miss misconfigured Pod specs`,
      secure: `# Automated guardrails:
# - CI: trivy image, kube-linter, checkov
# - Admission: PSA, OPA Gatekeeper, Kyverno
# - Cluster: kube-bench (CIS), Kubescape (NSA/MITRE)
# - Runtime: Falco, Tetragon`,
    },
    key_takeaways: [
      "Use `kube-bench` for CIS Benchmarks, `Trivy`/`Grype` for image CVEs, `OPA`/`Kyverno` for policy enforcement, and `Falco` for runtime alerts.",
    ],
  },
};

function getVisualForQuestion(q) {
  const sub = (q.subdomain || "").trim();
  const base = SUBDOMAIN_VISUALS[sub] || SUBDOMAIN_VISUALS["API Server"];

  // Also add question-specific context to the visual explanation so every question feels deeply explained
  const correctLabels = (q.correct_answers || [])
    .map((idx) => q.options?.[idx])
    .filter(Boolean);

  const takeaways = [...(base.key_takeaways || [])];
  if (correctLabels.length === 1) {
    takeaways.unshift(`Exam Anchor: ${correctLabels[0]}`);
  } else if (correctLabels.length > 1) {
    takeaways.unshift(`Exam Anchors (${correctLabels.length} correct): ${correctLabels.join(" • ")}`);
  }

  return {
    diagram_title: base.diagram_title,
    diagram_caption: base.diagram_caption,
    diagram_mermaid: base.diagram_mermaid,
    yaml_diff: base.yaml_diff || null,
    key_takeaways: takeaways,
    atlas_topic_id: base.atlas_topic_id || "api-pipeline",
  };
}

function main() {
  const files = fs.readdirSync(SRC_DIR).filter((f) => f.endsWith(".mjs")).sort();
  const all = [];
  let globalId = 1;

  for (const file of files) {
    const raw = fs.readFileSync(path.join(SRC_DIR, file), "utf8");
    const match = raw.match(/=\s*(\[[\s\S]*\])\s*;?\s*$/);
    if (!match) {
      throw new Error(`Could not parse array in ${file}`);
    }
    const items = JSON.parse(match[1]);
    for (const q of items) {
      const domain = (q.domain || "").trim();
      const subdomain = (q.subdomain || "").trim();
      const visual = getVisualForQuestion({ ...q, domain, subdomain });

      all.push({
        id: globalId++,
        source_id: q.id,
        question: (q.question || "").trim(),
        options: (q.options || []).map((o) => String(o).trim()),
        correct_answers: q.correct_answers || [],
        explanation: (q.explanation || "").trim(),
        question_type: q.question_type || "single-choice",
        domain,
        subdomain,
        sources: (q.sources || []).map((s) => ({
          name: (s.name || "Kubernetes Docs").trim(),
          url: (s.url || "").trim(),
        })),
        diagram_title: visual.diagram_title,
        diagram_caption: visual.diagram_caption,
        diagram_mermaid: visual.diagram_mermaid,
        yaml_diff: visual.yaml_diff,
        key_takeaways: visual.key_takeaways,
        atlas_topic_id: visual.atlas_topic_id,
      });
    }
  }

  // Keep reviewed corrections when rebuilding from the original exports.
  // Refuse stale mappings rather than applying a fix to a different question.
  const corrections = JSON.parse(fs.readFileSync(CORRECTIONS_FILE, "utf8"));
  const correctedIds = new Set();
  for (const correction of corrections) {
    const question = all.find((item) => item.id === correction.id);
    if (
      correctedIds.has(correction.id) ||
      !question ||
      question.source_id !== correction.source_id ||
      question.question !== correction.original_question
    ) {
      throw new Error(`Correction ${correction.id} does not match the source export`);
    }
    correctedIds.add(correction.id);
    Object.assign(question, correction.changes);
  }

  fs.mkdirSync(path.dirname(OUT_FILE), { recursive: true });
  fs.writeFileSync(OUT_FILE, JSON.stringify(all, null, 2));
  console.log(`Generated ${all.length} enriched KCSA questions -> ${OUT_FILE}`);
}

main();
