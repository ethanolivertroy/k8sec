# Candidate question fact-check

Reviewed all 64 existing candidate questions, answer choices, and explanations. Added and checked 20 further questions from Kubernetes documentation. Sources remain in this audit; the candidate data contains no provenance fields.

Corrected three ambiguities: missing RBAC permission versus explicit deny (014); API-group scope of resource wildcards (016); Pod configuration, rather than image artifacts, requesting privileged execution (039).

| Candidate | Result | Learning objective | Evidence |
| --- | --- | --- | --- |
| kcsa-candidate-001 | verified | Understand additive network policy rules | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-002 | verified | Preserve required DNS access | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-003 | verified | Identify network policy enforcement prerequisites | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-004 | verified | Evaluate ingress and egress together | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-005 | verified | Understand combined peer selectors | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-006 | verified | Distinguish network filtering from encryption | [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-007 | verified | Prefer time-limited workload credentials | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-008 | verified | Understand projected token rotation | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-009 | verified | Validate intended token audiences | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-010 | verified | Scope cross-namespace RBAC access | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-011 | verified | Distinguish warning from enforcement | [Primary reference](https://kubernetes.io/docs/concepts/security/pod-security-admission/) |
| kcsa-candidate-012 | verified | Understand Pod admission for workload controllers | [Primary reference](https://kubernetes.io/docs/concepts/security/pod-security-admission/) |
| kcsa-candidate-013 | verified | Apply least privilege within a namespace | [Primary reference](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-014 | corrected | Recognize sensitive read permissions | [Primary reference](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-015 | verified | Recognize indirect access through workloads | [Primary reference](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-016 | corrected | Understand wildcard permission risks | [Primary reference](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-017 | verified | Review permissions over time | [Primary reference](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-018 | verified | Distinguish encoding from encryption | [Primary reference](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) |
| kcsa-candidate-019 | verified | Limit exposure within a Pod | [Primary reference](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) |
| kcsa-candidate-020 | verified | Protect credentials after retrieval | [Primary reference](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) |
| kcsa-candidate-021 | verified | Understand external secret stores | [Primary reference](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) |
| kcsa-candidate-022 | verified | Use namespace boundaries for differing trust levels | [Primary reference](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) |
| kcsa-candidate-023 | verified | Understand container-level security settings | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
| kcsa-candidate-024 | verified | Identify syscall filtering | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
| kcsa-candidate-025 | verified | Choose a runtime-provided seccomp profile | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
| kcsa-candidate-026 | verified | Understand custom profile prerequisites | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
| kcsa-candidate-027 | verified | Distinguish filesystem group from process UID | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
| kcsa-candidate-028 | verified | Understand encryption migration | [Primary reference](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) |
| kcsa-candidate-029 | verified | Understand transparent decryption | [Primary reference](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) |
| kcsa-candidate-030 | verified | Distinguish API storage from application storage | [Primary reference](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) |
| kcsa-candidate-031 | verified | Understand encryption configuration order | [Primary reference](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) |
| kcsa-candidate-032 | verified | Protect encryption key material | [Primary reference](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/) |
| kcsa-candidate-033 | verified | Distinguish provider and customer responsibilities | [Primary reference](https://aws.amazon.com/compliance/shared-responsibility-model/) |
| kcsa-candidate-034 | verified | Identify customer configuration responsibilities | [Primary reference](https://aws.amazon.com/compliance/shared-responsibility-model/) |
| kcsa-candidate-035 | verified | Distinguish image authenticity from vulnerability status | [Primary reference](https://docs.sigstore.dev/cosign/verifying/verify/), [Primary reference](https://kubernetes.io/docs/concepts/security/security-checklist/) |
| kcsa-candidate-036 | verified | Separate registry pull and push permissions | [Primary reference](https://docs.docker.com/docker-hub/repos/manage/access/) |
| kcsa-candidate-037 | verified | Recognize ongoing dependency management | [Primary reference](https://docs.docker.com/build/building/best-practices/), [Primary reference](https://kubernetes.io/docs/concepts/security/security-checklist/) |
| kcsa-candidate-038 | verified | Connect base-image maintenance to deployed artifacts | [Primary reference](https://docs.docker.com/build/building/best-practices/), [Primary reference](https://kubernetes.io/docs/concepts/security/security-checklist/) |
| kcsa-candidate-039 | corrected | Apply independent controls for independent risks | [Primary reference](https://kubernetes.io/docs/concepts/security/pod-security-admission/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) |
| kcsa-candidate-040 | verified | Choose enforcement for custom workload requirements | [Primary reference](https://kubernetes.io/docs/concepts/security/pod-security-admission/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) |
| kcsa-candidate-041 | verified | Understand the limits of namespace separation | [Primary reference](https://kubernetes.io/docs/concepts/security/multi-tenancy/), [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-042 | verified | Limit lateral movement | [Primary reference](https://kubernetes.io/docs/concepts/security/multi-tenancy/), [Primary reference](https://kubernetes.io/docs/concepts/services-networking/network-policies/) |
| kcsa-candidate-043 | verified | Distinguish request filtering from secure application code | [Primary reference](https://community.owasp.org/Web_Application_Firewall) |
| kcsa-candidate-044 | verified | Identify controls at the container layer | [Primary reference](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/), [Primary reference](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) |
| kcsa-candidate-045 | verified | Distinguish resource isolation from resource limits | [Primary reference](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/), [Primary reference](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) |
| kcsa-candidate-046 | verified | Recognize the shared-kernel boundary | [Primary reference](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/), [Primary reference](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) |
| kcsa-candidate-047 | verified | Secure direct node API access independently | [Primary reference](https://kubernetes.io/docs/concepts/security/security-checklist/) |
| kcsa-candidate-048 | verified | Understand the limits of vulnerability scanning | [Primary reference](https://kubernetes.io/docs/concepts/security/security-checklist/), [Primary reference](https://kubernetes.io/docs/concepts/security/controlling-access/), [Primary reference](https://api-security.owasp.org/editions/2023/en/0xa1-broken-object-level-authorization/) |
| kcsa-candidate-049 | verified | Treat kubeconfig as executable trust input | [Primary reference](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/), [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/authentication/#client-go-credential-plugins) |
| kcsa-candidate-050 | verified | Protect control-plane identities | [Primary reference](https://kubernetes.io/docs/concepts/security/controlling-access/) |
| kcsa-candidate-051 | verified | Understand security consequences of a Pod boundary | [Primary reference](https://kubernetes.io/docs/concepts/workloads/pods/) |
| kcsa-candidate-052 | verified | Evaluate additive RBAC grants | [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) |
| kcsa-candidate-053 | verified | Distinguish identity checks from permission checks | [Primary reference](https://kubernetes.io/docs/concepts/security/controlling-access/) |
| kcsa-candidate-054 | verified | Separate a policy standard from its enforcement | [Primary reference](https://kubernetes.io/docs/concepts/security/pod-security-admission/) |
| kcsa-candidate-055 | verified | Investigate controller-backed persistence | [Primary reference](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/) |
| kcsa-candidate-056 | verified | Recognize credential theft from a compromised workload | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-057 | verified | Understand the scope of resource limits | [Primary reference](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) |
| kcsa-candidate-058 | verified | Use a component inventory during vulnerability response | [Primary reference](https://www.cisa.gov/sites/default/files/2024-10/SBOM%20Framing%20Software%20Component%20Transparency%202024.pdf), [Primary reference](https://tools.spdx.org/app/about/) |
| kcsa-candidate-059 | verified | Use build provenance to investigate artifact origin | [Primary reference](https://slsa.dev/spec/v1.2/provenance) |
| kcsa-candidate-060 | verified | Combine artifact assessment with behavioral detection | [Primary reference](https://falco.org/docs/) |
| kcsa-candidate-061 | verified | Separate secure transport from service authorization | [Primary reference](https://istio.io/latest/docs/concepts/security/) |
| kcsa-candidate-062 | verified | Interpret a hardening assessment within its scope | [Primary reference](https://www.cisecurity.org/benchmark/kubernetes) |
| kcsa-candidate-063 | verified | Recognize governance in NIST CSF 2.0 | [Primary reference](https://www.nist.gov/news-events/news/2024/02/nist-releases-version-20-landmark-cybersecurity-framework) |
| kcsa-candidate-064 | verified | Distinguish supply-chain assurance from runtime hardening | [Primary reference](https://slsa.dev/spec/v1.2/about) |
| kcsa-candidate-065 | verified | Protect confidential request bodies | [Primary reference](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) |
| kcsa-candidate-066 | verified | Evaluate audit policy rule order | [Primary reference](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) |
| kcsa-candidate-067 | verified | Distinguish operational Events from audit history | [Primary reference](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) |
| kcsa-candidate-068 | verified | Understand fail-closed admission | [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) |
| kcsa-candidate-069 | verified | Distinguish webhook errors from explicit rejections | [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) |
| kcsa-candidate-070 | verified | Distinguish mutation from validation | [Primary reference](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) |
| kcsa-candidate-071 | verified | Limit API object proliferation | [Primary reference](https://kubernetes.io/docs/concepts/policy/resource-quotas/) |
| kcsa-candidate-072 | verified | Supply default resource requirements | [Primary reference](https://kubernetes.io/docs/concepts/policy/resource-quotas/) |
| kcsa-candidate-073 | verified | Understand quota changes and existing workloads | [Primary reference](https://kubernetes.io/docs/concepts/policy/resource-quotas/) |
| kcsa-candidate-074 | verified | Understand namespace quota scope | [Primary reference](https://kubernetes.io/docs/concepts/policy/resource-quotas/) |
| kcsa-candidate-075 | verified | Recognize Secret subPath refresh limits | [Primary reference](https://kubernetes.io/docs/concepts/configuration/secret/) |
| kcsa-candidate-076 | verified | Plan immutable Secret rotation | [Primary reference](https://kubernetes.io/docs/concepts/configuration/secret/) |
| kcsa-candidate-077 | verified | Account for eventual credential projection | [Primary reference](https://kubernetes.io/docs/concepts/configuration/secret/) |
| kcsa-candidate-078 | verified | Evaluate ServiceAccount token mount precedence | [Primary reference](https://kubernetes.io/docs/concepts/security/service-accounts/) |
| kcsa-candidate-079 | verified | Understand user namespace UID mappings | [Primary reference](https://kubernetes.io/docs/concepts/workloads/pods/user-namespaces/) |
| kcsa-candidate-080 | verified | Recognize privileged-mode overrides | [Primary reference](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/) |
| kcsa-candidate-081 | verified | Distinguish AppArmor observation from blocking | [Primary reference](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/) |
| kcsa-candidate-082 | verified | Understand toleration semantics | [Primary reference](https://kubernetes.io/docs/concepts/scheduling-eviction/taint-and-toleration/) |
| kcsa-candidate-083 | verified | Combine controls for dedicated placement | [Primary reference](https://kubernetes.io/docs/concepts/scheduling-eviction/taint-and-toleration/) |
| kcsa-candidate-084 | verified | Understand root filesystem scope | [Primary reference](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) |
