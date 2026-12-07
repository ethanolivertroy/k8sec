use crate::model::Question;

/// Authentic Kubernetes Security manga comics, Kube-Kat commentary, and witty exam-anchor quips!
/// All 367 KCSA questions map cleanly to one of 10 illustrated 2-panel Kube-Kat manga comics.

pub struct ComicStripInfo {
    pub id: &'static str,
    pub title: &'static str,
    pub domain: &'static str,
    pub caption: &'static str,
    pub punchline: &'static str,
    pub art_key: ArtKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtKey {
    CatGuide,
    CatPanic,
    CatVictory,
    ComicAuthnAuthz,
    ComicAdmission,
    ComicFourCs,
    ComicEtcdSecrets,
    ComicNetworkPolicy,
    ComicKubeletControlPlane,
    ComicSupplyChain,
    ComicRuntimeIsolation,
    ComicThreatModel,
    ComicAuditCompliance,
    DiagFourCs,
    DiagApiPipeline,
    DiagControlPlane,
    DiagPodSecurity,
    DiagRbac,
    DiagNetworkMesh,
    DiagThreatModel,
    DiagSupplyChain,
}

impl ArtKey {
    pub fn is_wide_comic(self) -> bool {
        !matches!(self, Self::CatGuide | Self::CatPanic | Self::CatVictory)
    }
}

pub const COMIC_STRIPS: &[ComicStripInfo] = &[
    ComicStripInfo {
        id: "authn-authz",
        title: "Authentication vs. Authorization (401 vs. 403)",
        domain: "Kubernetes Security Fundamentals",
        caption: "Just because kube-apiserver knows who you are doesn't mean RBAC lets you touch prod.",
        punchline: "401 = \"Who are you?\" · 403 = \"I know who you are, and RBAC still says NO.\"",
        art_key: ArtKey::ComicAuthnAuthz,
    },
    ComicStripInfo {
        id: "admission-control",
        title: "Mutating vs. Validating Admission & PSA",
        domain: "Kubernetes Security Fundamentals",
        caption: "Mutating webhooks fix & inject defaults FIRST; Validating webhooks (like PSA) stamp the final verdict.",
        punchline: "Restricted PSA sees `privileged: true` and immediately pulls out the giant terracotta X stamp.",
        art_key: ArtKey::ComicAdmission,
    },
    ComicStripInfo {
        id: "etcd-secrets",
        title: "etcd & Secrets: Base64 Is NOT Encryption!",
        domain: "Kubernetes Cluster Component Security",
        caption: "By default, Secrets sit inside etcd as plain Base64. Enable EncryptionConfiguration (KMS v2 / AES) + mTLS!",
        punchline: "Anyone who can read etcd (or `list secrets` via RBAC) owns the whole cluster.",
        art_key: ArtKey::ComicEtcdSecrets,
    },
    ComicStripInfo {
        id: "network-policy",
        title: "Flat Cluster Networking vs. Default-Deny NetworkPolicy",
        domain: "Kubernetes Security Fundamentals",
        caption: "Kubernetes networking is wide open by default — deploy Default-Deny NetworkPolicies and explicit allow-lists.",
        punchline: "NetworkPolicies are enforced by your CNI (Calico/Cilium), NOT by kube-proxy!",
        art_key: ArtKey::ComicNetworkPolicy,
    },
    ComicStripInfo {
        id: "kubelet-control-plane",
        title: "Hardening Kubelet & Control Plane Components",
        domain: "Kubernetes Cluster Component Security",
        caption: "Disable anonymous Kubelet auth, close port 10255 (`readOnlyPort: 0`), use Webhook AuthZ, and enable NodeRestriction.",
        punchline: "Bind controller-manager & scheduler to 127.0.0.1 and enforce mTLS everywhere.",
        art_key: ArtKey::ComicKubeletControlPlane,
    },
    ComicStripInfo {
        id: "four-cs",
        title: "The 4C's of Cloud Native Security & Blocking IMDS",
        domain: "Overview of Cloud Native Security",
        caption: "Security nests inward (Cloud → Cluster → Container → Code). Always block Pod egress to `169.254.169.254`!",
        punchline: "Hardening Code won't save you if a compromised Pod steals your Cloud IAM role from IMDS.",
        art_key: ArtKey::ComicFourCs,
    },
    ComicStripInfo {
        id: "supply-chain",
        title: "Supply Chain: Bloated :latest vs. Distroless + Cosign + SBOM",
        domain: "Overview of Cloud Native Security",
        caption: "Scan with Trivy, build minimal distroless images, attach an SPDX/CycloneDX SBOM, sign with Cosign, and pin `@sha256`.",
        punchline: "Friends don't let friends deploy unsigned `:latest` images to production.",
        art_key: ArtKey::ComicSupplyChain,
    },
    ComicStripInfo {
        id: "runtime-isolation",
        title: "Shared Host Kernel (runc) vs. Sandboxed Runtimes (gVisor / Kata)",
        domain: "Overview of Cloud Native Security",
        caption: "Standard containers share the host Linux kernel; RuntimeClass sandboxes (gVisor/Kata) + Seccomp add real isolation.",
        punchline: "Namespaces isolate visibility; cgroups cap resources; Seccomp & gVisor protect the kernel.",
        art_key: ArtKey::ComicRuntimeIsolation,
    },
    ComicStripInfo {
        id: "threat-model",
        title: "Threat Modeling (STRIDE) & Sealing Container Escapes",
        domain: "Kubernetes Threat Model",
        caption: "Avoid `hostPath: /` and NEVER mount `docker.sock` / `containerd.sock`. Drop ALL capabilities and run non-root!",
        punchline: "STRIDE maps every attack path (Spoofing, Tampering, Repudiation, Info Disclosure, DoS, Elevation).",
        art_key: ArtKey::ComicThreatModel,
    },
    ComicStripInfo {
        id: "audit-compliance",
        title: "Runtime Detection (Falco) + Audit Logs & CIS kube-bench",
        domain: "Compliance and Security Frameworks",
        caption: "Falco catches unexpected `/bin/sh` shells via eBPF in real time; kube-bench verifies CIS compliance; Audit logs record every API call.",
        punchline: "Log Secrets at `Metadata` audit level only — never `RequestResponse`!",
        art_key: ArtKey::ComicAuditCompliance,
    },
    ComicStripInfo {
        id: "privileged-panic",
        title: "When Someone Runs `privileged: true` in Prod",
        domain: "Kubernetes Threat Model",
        caption: "Congrats, your container just escaped to the host node. Hope you enjoy explaining that to incident response!",
        punchline: "Fix: `runAsNonRoot: true`, `allowPrivilegeEscalation: false`, `capabilities.drop: [\"ALL\"]`.",
        art_key: ArtKey::CatPanic,
    },
    ComicStripInfo {
        id: "hardened-victory",
        title: "Passing `kubectl auth can-i` with Least Privilege",
        domain: "Overview of Cloud Native Security",
        caption: "Distroless image, pinned SHA256 digest, encrypted etcd, Restricted PSA, and Default-Deny NetworkPolicy.",
        punchline: "Kube-Kat approves. Zero wildcards (`*`), zero `:latest` tags, zero regrets.",
        art_key: ArtKey::CatVictory,
    },
];

pub fn find_comic(id: &str) -> &'static ComicStripInfo {
    COMIC_STRIPS
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&COMIC_STRIPS[0])
}

/// Maps EVERY SINGLE ONE of the 367 KCSA questions to its most relevant 2-panel Kube-Kat manga comic!
pub fn comic_for_question(q: &Question) -> &'static ComicStripInfo {
    let sub = q.subdomain.as_str();
    let q_lower = q.question.to_lowercase();

    // 1. High-precision keyword overrides when a question mentions a super specific concept
    if q_lower.contains("etcd") || q_lower.contains("base64") || q_lower.contains("encryption at rest") {
        return find_comic("etcd-secrets");
    }
    if q_lower.contains("falco") || q_lower.contains("kube-bench") || q_lower.contains("audit log") || q_lower.contains("audit policy") {
        return find_comic("audit-compliance");
    }
    if q_lower.contains("169.254") || q_lower.contains("metadata") || q_lower.contains("4c") {
        return find_comic("four-cs");
    }
    if q_lower.contains("gvisor") || q_lower.contains("kata") || q_lower.contains("seccomp") || q_lower.contains("apparmor") || q_lower.contains("cgroup") {
        return find_comic("runtime-isolation");
    }
    if q_lower.contains("trivy") || q_lower.contains("cosign") || q_lower.contains("sbom") || q_lower.contains("slsa") || q_lower.contains("distroless") {
        return find_comic("supply-chain");
    }
    if q_lower.contains("networkpolicy") || q_lower.contains("network policy") || q_lower.contains("service mesh") || q_lower.contains("mtls") || q_lower.contains("istio") {
        return find_comic("network-policy");
    }
    if q_lower.contains("admission") || q_lower.contains("mutating") || q_lower.contains("validating") || q_lower.contains("pod security") || q_lower.contains("podsecurity") || q_lower.contains("psa") || q_lower.contains("pss") {
        return find_comic("admission-control");
    }
    if q_lower.contains("rbac") || q_lower.contains("rolebinding") || q_lower.contains("clusterrole") || q_lower.contains("serviceaccount") || q_lower.contains("authentication") || q_lower.contains("authorization") {
        return find_comic("authn-authz");
    }

    // 2. Exact subdomain mapping covering all 47 KCSA subdomains
    match sub {
        "The 4Cs of Cloud Native Security"
        | "Cloud Provider and Infrastructure Security"
        | "Workload and Application Code Security" => find_comic("four-cs"),

        "Artifact Repository and Image Security"
        | "Image Repository"
        | "Supply Chain Security"
        | "Supply Chain Compliance" => find_comic("supply-chain"),

        "Isolation Techniques" | "Container Runtime" => find_comic("runtime-isolation"),

        "Etcd" | "Secrets" | "Access to Sensitive Data" => find_comic("etcd-secrets"),

        "Network Policy"
        | "Isolation and Segmentation"
        | "Container Networking"
        | "KubeProxy"
        | "Service Mesh"
        | "Connectivity"
        | "Attacker on the Network" => find_comic("network-policy"),

        "Pod Security Standards"
        | "Pod Security Admissions"
        | "Admission Control"
        | "Pod" => find_comic("admission-control"),

        "Authentication" | "Authorization" | "Client Security" | "PKI" => find_comic("authn-authz"),

        "Kubelet"
        | "Controller Manager"
        | "Scheduler"
        | "Storage"
        | "API Server"
        | "Kubernetes Configuration" => find_comic("kubelet-control-plane"),

        "Kubernetes Trust Boundaries and Data Flow"
        | "Privilege Escalation"
        | "Malicious Code Execution and Compromised Applications in Containers"
        | "Persistence"
        | "Denial of Service"
        | "Threat Modeling Frameworks" => find_comic("threat-model"),

        "Audit Logging"
        | "Observability"
        | "Compliance Frameworks"
        | "Controls and Frameworks"
        | "Automation and Tooling" => find_comic("audit-compliance"),

        _ => find_comic("authn-authz"),
    }
}

/// Maps each of the 8 Study Guide chapters to its Eraser architecture diagram!
pub fn diagram_for_atlas(chapter_id: &str) -> ArtKey {
    match chapter_id {
        "four-cs" => ArtKey::DiagFourCs,
        "api-pipeline" => ArtKey::DiagApiPipeline,
        "control-plane" => ArtKey::DiagControlPlane,
        "pod-security" => ArtKey::DiagPodSecurity,
        "rbac-identity" => ArtKey::DiagRbac,
        "network-security" => ArtKey::DiagNetworkMesh,
        "threat-model" => ArtKey::DiagThreatModel,
        "supply-chain" => ArtKey::DiagSupplyChain,
        _ => ArtKey::DiagFourCs,
    }
}

/// Maps each of the 8 Architecture Atlas chapters to its matching 2-panel manga comic!
pub fn comic_for_atlas(chapter_id: &str) -> &'static ComicStripInfo {
    match chapter_id {
        "four-cs" => find_comic("four-cs"),
        "api-pipeline" => find_comic("authn-authz"),
        "control-plane" => find_comic("kubelet-control-plane"),
        "pod-security" => find_comic("admission-control"),
        "rbac-identity" => find_comic("authn-authz"),
        "network-security" => find_comic("network-policy"),
        "threat-model" => find_comic("threat-model"),
        "supply-chain" => find_comic("supply-chain"),
        _ => find_comic("four-cs"),
    }
}

pub fn mascot_greeting(mastered: usize, streak: u32) -> (&'static str, &'static str) {
    if streak >= 5 {
        (
            "STREAK ON FIRE!",
            "Kube-Kat says: You're locking down clusters faster than someone can run `kubectl delete pod --all`.",
        )
    } else if mastered == 0 {
        (
            "OHAYO, KUBESTRONAUT!",
            "\"Base64 is NOT encryption!\" — Pick any chapter below and let's harden this cluster together.",
        )
    } else {
        (
            "KUBE-KAT SAYS",
            "\"Mutating runs before Validating, and never trust `:latest` in production!\"",
        )
    }
}

pub fn correct_quip(question_id: u32, domain: &str) -> &'static str {
    let pool: &[&str] = match domain {
        "Overview of Cloud Native Security" => &[
            "Defense-in-depth unlocked! Your containers are now officially distroless and unbothered.",
            "No `:latest` tag in sight. Supply chain secured, Kube-Kat approves!",
            "Cloud, Cluster, Container, Code — all 4 C's nodding in respect.",
        ],
        "Kubernetes Cluster Component Security" => &[
            "etcd is encrypted, Kubelet has `readOnlyPort: 0`, and the control plane sleeps peacefully.",
            "kube-apiserver just gave you a crisp `200 OK`.",
            "Your control plane is tighter than `--bind-address=127.0.0.1`.",
        ],
        "Kubernetes Security Fundamentals" => &[
            "RBAC approved! Least privilege achieved with zero wildcards (`*`).",
            "Restricted Pod Security Admission stamped this answer CERTIFIED.",
            "NetworkPolicy bouncer let that answer right through on port 443.",
        ],
        "Kubernetes Threat Model" => &[
            "Lateral movement blocked! Attackers bounced straight off your trust boundary.",
            "Container escape attempt denied. Seccomp sends its regards.",
            "STRIDE threat neutralized before it even touched `169.254.169.254`.",
        ],
        "Platform Security" => &[
            "Strict mTLS handshake complete! Not a single plaintext packet left standing.",
            "PKI certs rotated before expiry — you just saved Friday night on-call.",
            "Falco saw zero suspicious shells. Clean run!",
        ],
        _ => &[
            "kube-bench just printed all GREEN `[PASS]` checks on that one!",
            "CIS Benchmark compliant and SBOM-attested. Chef's kiss.",
            "Audit log recorded: `verb: \"ace\", status: 200`.",
        ],
    };
    pool[(question_id as usize) % pool.len()]
}

pub fn wrong_quip(question_id: u32, subdomain: &str) -> &'static str {
    if subdomain.contains("Secret") || subdomain.contains("Etcd") {
        return "Plot twist: Base64 wasn't encryption! Check Kube-Kat's etcd comic & diagram!";
    }
    if subdomain.contains("Pod Security") {
        return "PSA just hit the giant red REJECT stamp! Peek at the comic & YAML diff.";
    }
    if subdomain.contains("Network") {
        return "Flat cluster networking strikes again — check Kube-Kat's NetworkPolicy bouncer comic!";
    }
    if subdomain.contains("Authorization") {
        return "403 Forbidden! Remember: RBAC is purely additive — no explicit deny rules.";
    }
    let pool = [
        "Whoa — laptop's smoking! Someone left `privileged: true` on. Check the comic!",
        "Cluster cat is panicking! Look at the comic & diagram on the right — it'll click instantly.",
        "403 Oops! Better to catch this here than on the Linux Foundation KCSA exam.",
        "Pod entered `CrashLoopBackOff` — check the comic & hardening diff to patch it up!",
    ];
    pool[(question_id as usize) % pool.len()]
}

pub fn domain_meme_tip(domain: &str) -> &'static str {
    match domain {
        "Overview of Cloud Native Security" => "Meme rule: Putting a vulnerable app in a container does not magically make it secure (looking at you, Dilbert's boss).",
        "Kubernetes Cluster Component Security" => "Meme rule: Whoever owns `etcd` owns the whole cluster — never skip mTLS or EncryptionConfiguration.",
        "Kubernetes Security Fundamentals" => "Meme rule: `PodSecurityPolicy` (PSP) died in v1.25 so `PodSecurityAdmission` (PSA) could live.",
        "Kubernetes Threat Model" => "Meme rule: Mounting `/var/run/docker.sock` in a Pod is just handing out free root shells.",
        "Platform Security" => "Meme rule: If your `kube-apiserver` cert expires at 2 AM, you're not sleeping.",
        "Compliance and Security Frameworks" => "Meme rule: `kube-bench` checks CIS Benchmarks; `Falco` catches the person running `/bin/sh` in prod.",
        _ => "Meme rule: Always check `kubectl auth can-i` before pushing RBAC to prod!",
    }
}
