"""Fact-checked primary KCSA and cell-biology bibliography."""

from __future__ import annotations

KD = "https://kubernetes.io/docs/"
CS = KD + "concepts/"
SEC = CS + "security/"
NET = CS + "services-networking/"
REF = KD + "reference/access-authn-authz/"
BOOKS = "https://www.ncbi.nlm.nih.gov/books/"
PMC = "https://pmc.ncbi.nlm.nih.gov/articles/"

BIB = [
    (
        "Exam & Cloud Native Security (D1)",
        [
            ("KCSA", "Linux Foundation", "Official KCSA certification & domains", "https://training.linuxfoundation.org/certification/kubernetes-and-cloud-native-security-associate-kcsa/"),
            ("KCSA", "CNCF", "KCSA Curriculum outline", "https://github.com/cncf/curriculum/blob/main/kcsa/README.md"),
            ("D1.1", "Kubernetes", "Cloud native security & 4Cs overview", SEC + "cloud-native-security/"),
            ("D1.1", "Kubernetes", "Historical 4Cs security model (v1.27)", "https://raw.githubusercontent.com/kubernetes/website/release-1.27/content/en/docs/concepts/security/overview.md"),
            ("D1.2", "AWS / Azure", "Cloud shared responsibility & EKS IAM", "https://docs.aws.amazon.com/eks/latest/userguide/security.html"),
            ("D1.2", "AWS EC2", "Instance Metadata Service (IMDSv2)", "https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instancedata-data-retrieval.html"),
            ("D1.4", "Kubernetes", "Linux kernel constraints & RuntimeClass", SEC + "linux-kernel-security-constraints/"),
            ("D1.4", "Kubernetes", "RuntimeClass sandboxed isolation", CS + "containers/runtime-class/"),
            ("D1.5", "Kubernetes", "Container images & digest pinning", CS + "containers/images/"),
            ("D1.6", "OWASP", "Static analysis & dependency checks", "https://community.owasp.org/controls/Static_Code_Analysis"),
        ],
    ),
    (
        "Cluster Component Security (D2)",
        [
            ("D2.1", "Kubernetes", "Cluster architecture & components", CS + "overview/components/"),
            ("D2.1", "Kubernetes", "Controlling access to the API server", SEC + "controlling-access/"),
            ("D2.2", "Kubernetes", "Controllers & kube-controller-manager", CS + "architecture/controller/"),
            ("D2.3", "Kubernetes", "kube-scheduler overview & options", CS + "scheduling-eviction/kube-scheduler/"),
            ("D2.4", "Kubernetes", "Kubelet authN, authZ & Node authorizer", REF + "kubelet-authn-authz/"),
            ("D2.4", "Kubernetes", "Node authorization mode", REF + "node/"),
            ("D2.5", "Kubernetes", "Container Runtime Interface (CRI)", CS + "architecture/cri/"),
            ("D2.6", "Kubernetes", "Virtual IPs & kube-proxy modes", KD + "reference/networking/virtual-ips/"),
            ("D2.7", "Kubernetes", "Pod & container SecurityContext", KD + "tasks/configure-pod-container/security-context/"),
            ("D2.8", "Kubernetes", "Operating & encrypting etcd at rest", KD + "tasks/administer-cluster/encrypt-data/"),
            ("D2.10", "Kubernetes", "Organizing & securing kubeconfig", CS + "configuration/organize-cluster-access-kubeconfig/"),
            ("D2.11", "Kubernetes", "Persistent Volumes & CSI storage", CS + "storage/persistent-volumes/"),
        ],
    ),
    (
        "Security Fundamentals & Threat Model (D3–D4)",
        [
            ("D3.1", "Kubernetes", "Pod Security Standards (PSS)", SEC + "pod-security-standards/"),
            ("D3.2", "Kubernetes", "Pod Security Admission (PSA)", SEC + "pod-security-admission/"),
            ("D3.3", "Kubernetes", "API authentication & bound tokens", REF + "authentication/"),
            ("D3.4", "Kubernetes", "RBAC authorization & good practices", REF + "rbac/"),
            ("D3.5", "Kubernetes", "Secrets & good practices", SEC + "secrets-good-practices/"),
            ("D3.6", "Kubernetes", "Multi-tenancy & isolation boundaries", SEC + "multi-tenancy/"),
            ("D3.7", "Kubernetes", "Kubernetes audit logging", KD + "tasks/debug/debug-cluster/audit/"),
            ("D3.8", "Kubernetes", "NetworkPolicies & peer selectors", NET + "network-policies/"),
            ("D4.1", "Kubernetes", "Securing a cluster & trust boundaries", KD + "tasks/administer-cluster/securing-a-cluster/"),
            ("D4.3", "Kubernetes", "ResourceQuotas, LimitRanges & APF", CS + "policy/resource-quotas/"),
            ("D4.3", "Kubernetes", "API Priority and Fairness", CS + "cluster-administration/flow-control/"),
            ("D4.6", "Kubernetes", "ServiceAccount token mounting", SEC + "service-accounts/"),
        ],
    ),
    (
        "Platform Security & Compliance (D5–D6)",
        [
            ("D5.1", "Sigstore", "Cosign signature verification", "https://docs.sigstore.dev/cosign/verifying/verify/"),
            ("D5.2", "Kubernetes", "Pulling images from private registries", KD + "tasks/configure-pod-container/pull-image-private-registry/"),
            ("D5.3", "OpenTelemetry", "Observability signals (logs/metrics/traces)", "https://opentelemetry.io/docs/concepts/signals/"),
            ("D5.3", "Falco", "Runtime syscall security detection", "https://falco.org/docs/"),
            ("D5.4", "Istio", "PeerAuthentication & strict mTLS", "https://istio.io/latest/docs/reference/config/security/peer_authentication/"),
            ("D5.5", "Kubernetes", "PKI certificates & CSRs", KD + "setup/best-practices/certificates/"),
            ("D5.7", "Kubernetes", "Dynamic admission & ValidatingAdmissionPolicy", REF + "extensible-admission-controllers/"),
            ("D6.1", "NIST", "Cybersecurity Framework (CSF) 2.0", "https://www.nist.gov/publications/nist-cybersecurity-framework-csf-20"),
            ("D6.1", "CIS", "CIS Kubernetes Benchmarks", "https://www.cisecurity.org/benchmark/kubernetes"),
            ("D6.2", "Microsoft / MITRE", "STRIDE & ATT&CK for Containers", "https://attack.mitre.org/matrices/enterprise/containers/"),
            ("D6.3", "SPDX / CycloneDX", "SBOM standards & SLSA v1.2 Build track", "https://slsa.dev/spec/v1.2/build-track-basics"),
            ("D6.4", "Aqua / OPA", "kube-bench, Trivy & Gatekeeper", "https://aquasecurity.github.io/kube-bench/latest/flags-and-commands/"),
        ],
    ),
    (
        "Cell Biology & Clinical Biophysics",
        [
            ("BIO", "OpenStax", "Biology 2e • Eukaryotic cells & organelles", "https://openstax.org/books/biology-2e/pages/4-3-eukaryotic-cells"),
            ("BIO", "OpenStax", "Anatomy & Physiology • Homeostasis", "https://openstax.org/books/anatomy-and-physiology-2e/pages/1-5-homeostasis"),
            ("BIO", "Alberts et al.", "Molecular Biology of the Cell • Nuclear pores", BOOKS + "NBK26932/"),
            ("BIO", "Alberts et al.", "Mitochondria & oxidative phosphorylation", BOOKS + "NBK26894/"),
            ("BIO", "Cooper", "The endoplasmic reticulum & protein sorting", BOOKS + "NBK9889/"),
            ("D3.8", "Colombini", "Ceramide channels & apoptosis • 2010", "https://pubmed.ncbi.nlm.nih.gov/20100454/"),
            ("D3.8", "Siskind et al.", "Ceramide permeability to proteins • 2002", PMC + "PMC2246046/"),
            ("D3.8", "Colombini", "VDAC structure & selectivity • 2016", "https://pubmed.ncbi.nlm.nih.gov/26826035/"),
            ("D6.1", "HHS", "HIPAA Security Rule overview", "https://www.hhs.gov/hipaa/for-professionals/security/laws-regulations/index.html"),
        ],
    ),
]
