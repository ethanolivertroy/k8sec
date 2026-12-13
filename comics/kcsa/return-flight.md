# Return flight · 50 mixed cases

[Back to Flight 43](README.md) · [Score by stop](#score-by-stop)

Write your answers down before opening the explanations. Mark every guess. These are original study questions. They follow the published domain weights.

**1. An audit policy’s first matching rule selects None. A later rule would select RequestResponse. What is recorded for this match?**

- **A** Both events
- **B** No event
- **C** Request and response bodies

<details><summary>Check your answer</summary>

**B · No event**

The first matching audit rule determines the level. None suppresses the event. [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/)

</details>

**2. A control loop sees a difference between the current and desired replica counts. What is its next job?**

- **A** Select a node for each missing Pod
- **B** Issue changes toward the desired count
- **C** Start the containers on each worker

<details><summary>Check your answer</summary>

**B · Issue changes toward the desired count**

The controller works through the API to reconcile state. The scheduler places the new Pods later. [Controllers](https://kubernetes.io/docs/concepts/architecture/controller/)

</details>

**3. A matching validating webhook times out. Its failurePolicy is Fail. What happens to that API request?**

- **A** The API server skips that check
- **B** The request waits indefinitely
- **C** The request is rejected

<details><summary>Check your answer</summary>

**C · The request is rejected**

Fail closes the path on a call error. Ignore would skip that error. An explicit rejection is different from a timeout. [Dynamic admission control](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/)

</details>

**4. Two containers share an ordinary Pod. What can one usually use to reach the other’s listening process on the loopback interface?**

- **A** A different Pod IP for each container
- **B** A Service name for each container
- **C** localhost and the listening port

<details><summary>Check your answer</summary>

**C · localhost and the listening port**

Containers in a Pod share the network namespace. Loopback and port space belong to that shared context. [Pods](https://kubernetes.io/docs/concepts/workloads/pods/)

</details>

**5. An ordinary reporting workload has cluster-admin privileges. Which change best reduces the consequences of compromise?**

- **A** Keep cluster-admin and rotate the token hourly
- **B** Grant only needed reads to a dedicated account
- **C** Keep cluster-admin with a read-only root filesystem

<details><summary>Check your answer</summary>

**B · Grant only needed reads to a dedicated account**

Minimize what the reporting identity can do. A short token lifetime and a read-only root filesystem still leave it powerful while the token is valid. [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/)

</details>

**6. A Deployment is stored successfully. Its new Pods fail Pod Security Admission. Is that consistent with enforcement?**

- **A** Yes, enforce checks the resulting Pods
- **B** No, PSA checks Deployments only
- **C** No, enforce merely records an annotation

<details><summary>Check your answer</summary>

**A · Yes, enforce checks the resulting Pods**

Warn and audit can inspect the template early. Enforce applies to the actual Pod objects. [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/)

</details>

**7. Pod networking works, yet the team never tested enforcement. What is the right way to verify a new traffic restriction?**

- **A** Inspect the selected Pods’ labels
- **B** Check the API accepted the policy
- **C** Test allowed and denied flows on an enforcing network

<details><summary>Check your answer</summary>

**C · Test allowed and denied flows on an enforcing network**

A cluster can accept a NetworkPolicy that its network implementation does not enforce. Test actual connectivity. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

</details>

**8. A Linux container stays runnable but slows as it approaches its CPU limit. Which mechanism best fits?**

- **A** Memory limit enforcement by OOM kill
- **B** Eviction due to node disk pressure
- **C** CPU throttling

<details><summary>Check your answer</summary>

**C · CPU throttling**

The kernel can throttle CPU at its configured limit. Memory pressure has different enforcement behavior. [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)

</details>

**9. A team wants an in-process CEL check on Pod labels and a binding that rejects violations. Which API fits?**

- **A** MutatingWebhookConfiguration
- **B** ValidatingAdmissionPolicy
- **C** ValidatingWebhookConfiguration

<details><summary>Check your answer</summary>

**B · ValidatingAdmissionPolicy**

A ValidatingAdmissionPolicy defines CEL checks. Its binding can apply Deny to matching requests. [Validating admission policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/)

</details>

**10. A component update affects containerd. Which part of the node’s job should the team test most directly?**

- **A** Filtering eligible nodes for a Pod
- **B** Resolving Service DNS records
- **C** Creating and managing containers

<details><summary>Check your answer</summary>

**C · Creating and managing containers**

containerd is a container runtime. Kubelet uses the Container Runtime Interface to request container operations. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/)

</details>

**11. Which Linux capability can a Restricted Pod add back after dropping ALL under current Pod Security Standards?**

- **A** SYS_ADMIN
- **B** NET_BIND_SERVICE
- **C** NET_ADMIN

<details><summary>Check your answer</summary>

**B · NET_BIND_SERVICE**

Restricted permits adding back only NET_BIND_SERVICE. The Pod must still meet the remaining requirements. [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)

</details>

**12. Sora fixes unsafe input handling, but the worker’s cloud role still has broad permissions. Which outer layer should she revisit?**

- **A** Code
- **B** Cloud
- **C** Container

<details><summary>Check your answer</summary>

**B · Cloud**

The cloud role belongs to infrastructure. The code fix helps with a separate risk inside the purse. [The original 4Cs model](https://raw.githubusercontent.com/kubernetes/website/release-1.27/content/en/docs/concepts/security/overview.md)

</details>

**13. A platform team wants a common place to authenticate clients and authorize Kubernetes resource requests. Which component exposes that API?**

- **A** kube-apiserver
- **B** kube-scheduler
- **C** kube-proxy

<details><summary>Check your answer</summary>

**A · kube-apiserver**

The API server is the control plane’s front end. The other components handle placement or Service routing. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/)

</details>

**14. Which ordinary API operation can skip admission after successful authentication and authorization?**

- **A** Create a Pod
- **B** Patch a Pod label
- **C** Watch Pods

<details><summary>Check your answer</summary>

**C · Watch Pods**

Read requests such as get, list and watch bypass admission. They still go through access checks. [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/)

</details>

**15. An app runs on Amazon EKS. Who decides which AWS permissions to grant its workload role?**

- **A** The customer running the app
- **B** The EKS control plane operators
- **C** The maintainer of the base image

<details><summary>Check your answer</summary>

**A · The customer running the app**

AWS operates the EKS control plane. The customer assigns and scopes the workload’s IAM permissions. [Amazon EKS workload roles](https://docs.aws.amazon.com/eks/latest/userguide/iam-roles-for-service-accounts.html)

</details>

**16. A client needs one named Secret. Which RBAC grant minimizes what it can read?**

- **A** get on that Secret via resourceNames
- **B** list on all Secrets in the namespace
- **C** watch on all Secrets in the namespace

<details><summary>Check your answer</summary>

**A · get on that Secret via resourceNames**

A named get can be scoped to that single Secret. General list and watch access can expose the contents of other Secrets too. [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

</details>

**17. Encryption at rest protects etcd. An API audit rule now records whole Secret response bodies. Which additional store could hold their values?**

- **A** The scheduler’s queue
- **B** The API server’s public CA bundle
- **C** The audit log backend

<details><summary>Check your answer</summary>

**C · The audit log backend**

Response bodies can put Secret values into another store. Minimize body logging and safeguard the audit backend. [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/)

</details>

**18. A cluster’s Service traffic works without kube-proxy. What could explain this?**

- **A** CoreDNS forwards the Service traffic
- **B** A networking implementation replaces it
- **C** The Ingress controller implements all ClusterIPs

<details><summary>Check your answer</summary>

**B · A networking implementation replaces it**

Kube-proxy is optional when another implementation provides equivalent Service forwarding behavior. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/)

</details>

**19. Two ordinary NetworkPolicies isolate the same Pod for ingress. One allows team A and the other team B. What is the combined ingress result?**

- **A** Both teams are allowed
- **B** Only the newest policy counts
- **C** Only senders in both teams qualify

<details><summary>Check your answer</summary>

**A · Both teams are allowed**

Standard NetworkPolicy allows combine by union within a direction. The source must also permit egress. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

</details>

**20. A claim is deleted and the bound PV uses Retain. What should the administrator expect?**

- **A** Manual reclamation of the stored data
- **B** Automatic deletion of the storage asset
- **C** Immediate reuse by any matching claim

<details><summary>Check your answer</summary>

**A · Manual reclamation of the stored data**

Retain leaves the underlying asset for manual handling after release. Delete can remove it with a supported provisioner. [Persistent volumes](https://kubernetes.io/docs/concepts/storage/persistent-volumes/)

</details>

**21. An Istio workload accepts plaintext and mesh mTLS. Which peer authentication mode permits that combination?**

- **A** PERMISSIVE
- **B** STRICT
- **C** DISABLE

<details><summary>Check your answer</summary>

**A · PERMISSIVE**

PERMISSIVE supports gradual adoption. STRICT requires mTLS for covered connections. Check the effective policy and exceptions. [Istio PeerAuthentication](https://istio.io/latest/docs/reference/config/security/peer_authentication/)

</details>

**22. An operator disputes approving a release. Records cannot establish who approved it. Which STRIDE concern best fits?**

- **A** Information disclosure
- **B** Tampering
- **C** Repudiation

<details><summary>Check your answer</summary>

**C · Repudiation**

Repudiation concerns denying an action when reliable supporting evidence is missing. [Microsoft STRIDE](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)

</details>

**23. A security alert reports an unexpected process in a container. Which initial response best supports investigation?**

- **A** Close the case if the image is signed
- **B** Contain and preserve evidence under the incident plan
- **C** Wait for the next image scan before responding

<details><summary>Check your answer</summary>

**B · Contain and preserve evidence under the incident plan**

Limit further impact while retaining evidence. An alert is a lead to investigate. Its full scope still needs confirmation. [EKS incident response](https://aws.github.io/aws-eks-best-practices/security/docs/incidents/)

</details>

**24. A workload needs an expiring Kubernetes identity token. Which option best supports automatic rotation?**

- **A** A custom long-lived token Secret
- **B** A static token from an image layer
- **C** A projected ServiceAccount token

<details><summary>Check your answer</summary>

**C · A projected ServiceAccount token**

The kubelet refreshes short-lived projected service account tokens. A manually created long-lived token Secret lacks this rotation. [Service accounts](https://kubernetes.io/docs/concepts/security/service-accounts/)

</details>

**25. A deployment policy trusts a specific build service. What best ties an image to that builder and the expected inputs?**

- **A** Verified provenance matching the image digest
- **B** An SBOM listing the packages in the image
- **C** An image signature without build details

<details><summary>Check your answer</summary>

**A · Verified provenance matching the image digest**

Verify who issued the build evidence, match its subject to the digest and check the recorded builder and inputs. [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance)

</details>

**26. An app bundles a library with a known security fix. Which step actually changes the vulnerable code in the running release?**

- **A** Rebuild and roll out with the fixed library
- **B** Re-sign the previous image digest
- **C** Rescan the running image

<details><summary>Check your answer</summary>

**A · Rebuild and roll out with the fixed library**

Update the dependency, test the rebuilt image and roll it out. Scans report findings. A fresh signature leaves the old bytes intact. [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/)

</details>

**27. Two mutually untrusted customers require strong separation of their control planes and worker nodes. What most directly meets that requirement?**

- **A** Two namespaces on a shared node
- **B** Dedicated nodes in one shared cluster
- **C** Separate clusters with dedicated nodes

<details><summary>Check your answer</summary>

**C · Separate clusters with dedicated nodes**

Namespaces still share a control plane. Dedicated nodes alone separate workers. Separate clusters with dedicated nodes address both boundaries. [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)

</details>

**28. During bursts of Kubernetes API calls, which feature separates traffic into priority levels and manages concurrency?**

- **A** API Priority and Fairness
- **B** Namespace ResourceQuota
- **C** A Pod PriorityClass

<details><summary>Check your answer</summary>

**A · API Priority and Fairness**

API Priority and Fairness classifies API requests and handles overload. Pod priority influences scheduling and quota caps resource use. [API priority and fairness](https://kubernetes.io/docs/concepts/cluster-administration/flow-control/)

</details>

**29. An Ingress describes a route to the menu Service but no component implements it. What is missing?**

- **A** An Ingress controller
- **B** A ClusterIP Service on its own
- **C** A DNS record on its own

<details><summary>Check your answer</summary>

**A · An Ingress controller**

The Ingress object specifies routing. A controller needs to implement those rules. [Kubernetes Ingress](https://kubernetes.io/docs/concepts/services-networking/ingress/)

</details>

**30. A node looks quiet now, but existing requests leave too little allocatable CPU for a new Pod. What does the scheduler normally do?**

- **A** Place it based on current CPU use
- **B** Ignore requests if a limit is set
- **C** Skip this node as infeasible

<details><summary>Check your answer</summary>

**C · Skip this node as infeasible**

The scheduler considers requested resources relative to allocatable capacity. A momentary dip in usage does not free reserved capacity. [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)

</details>

**31. A newly affected library version turns up in a public advisory. What helps locate releases that include it?**

- **A** A current SBOM for each release
- **B** The signer identities for each release
- **C** A history of the image tags in use

<details><summary>Check your answer</summary>

**A · A current SBOM for each release**

A software bill of materials inventories components. Check affected versions and actual exposure before deciding impact. [CycloneDX software inventory](https://cyclonedx.org/capabilities/sbom/)

</details>

**32. Two namespaces must keep API access and ordinary Pod traffic separate. Which pair directly addresses both?**

- **A** A ResourceQuota and a LimitRange
- **B** RBAC and enforced NetworkPolicies
- **C** Pod Security Admission and TLS

<details><summary>Check your answer</summary>

**B · RBAC and enforced NetworkPolicies**

RBAC scopes API actions. Enforced NetworkPolicies can restrict traffic between the workloads. [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)

</details>

**33. A policy selects a Pod for ingress only. No egress policy selects it. Under standard NetworkPolicy, what happens to its outbound connections?**

- **A** Egress stays non-isolated
- **B** All outbound traffic is denied
- **C** Only the allowed ingress peers are reachable

<details><summary>Check your answer</summary>

**A · Egress stays non-isolated**

Isolation is directional. An ingress policy alone does not isolate a Pod for egress. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

</details>

**34. Which backup most directly needs controls comparable to the cluster state store because it may contain Secret data?**

- **A** An etcd snapshot
- **B** A backup of public CA certificates
- **C** A history of node utilization

<details><summary>Check your answer</summary>

**A · An etcd snapshot**

A snapshot contains the data stored in etcd. Protect the file and any keys needed for recovery. [Operating etcd](https://kubernetes.io/docs/tasks/administer-cluster/configure-upgrade-etcd/)

</details>

**35. Which tool is designed to check Kubernetes configuration against CIS Kubernetes Benchmark tests?**

- **A** Falco
- **B** kube-bench
- **C** Cosign

<details><summary>Check your answer</summary>

**B · kube-bench**

kube-bench runs checks for a selected CIS benchmark. Verify platform and version coverage and review manual items. [kube-bench](https://github.com/aquasecurity/kube-bench)

</details>

**36. What does changing the active kubeconfig context normally select?**

- **A** A runtime class, node and Pod
- **B** A cluster, user and optional namespace
- **C** A ServiceAccount and a set of RBAC grants

<details><summary>Check your answer</summary>

**B · A cluster, user and optional namespace**

A context groups the target cluster and user with a namespace when specified. Always check the selected context. [Kubeconfig trust and contexts](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/)

</details>

**37. One RoleBinding grants list on Pods and a second grants get in the same namespace. Under RBAC alone, what may that subject do?**

- **A** Only the last grant applies
- **B** Both list and get
- **C** Only the verb in both bindings

<details><summary>Check your answer</summary>

**B · Both list and get**

RBAC permissions are additive. Grants from the matching bindings combine. [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

</details>

**38. A team wants concrete configuration recommendations for a Kubernetes security review. What fits best?**

- **A** An image signature
- **B** A software inventory
- **C** A CIS Kubernetes Benchmark

<details><summary>Check your answer</summary>

**C · A CIS Kubernetes Benchmark**

CIS publishes configuration guidance. An image signature and a component inventory answer different questions. [CIS Kubernetes Benchmarks](https://www.cisecurity.org/benchmark/kubernetes)

</details>

**39. The team mapped clients, API server and datastore. Which next step best exposes threats at their boundaries?**

- **A** List container versions for each node
- **B** Mark data, trust changes and controls on each crossing
- **C** Count the replicas behind each endpoint

<details><summary>Check your answer</summary>

**B · Mark data, trust changes and controls on each crossing**

A useful model shows what crosses each boundary, which parties control it and which protections apply. [Microsoft data flow diagrams](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-getting-started)

</details>

**40. The team must publish a trust bundle without enabling someone else to issue new certificates. Which item must remain private?**

- **A** The root CA certificate
- **B** An intermediate CA certificate
- **C** The CA signing key

<details><summary>Check your answer</summary>

**C · The CA signing key**

The certificates contain public keys. A CA signs certificates using its private key, which must be tightly protected. [PKI certificates and requirements](https://kubernetes.io/docs/setup/best-practices/certificates/)

</details>

**41. Which function added in NIST CSF 2.0 covers risk strategy, responsibilities and oversight?**

- **A** Recover
- **B** Govern
- **C** Detect

<details><summary>Check your answer</summary>

**B · Govern**

Govern sets direction and accountability. The other functions address risk, protections, detection, response and recovery. [NIST CSF 2.0](https://www.nist.gov/publications/nist-cybersecurity-framework-csf-20)

</details>

**42. A deployment agent only needs to fetch approved releases. Which registry permission best fits?**

- **A** Push and overwrite tags
- **B** Delete obsolete repositories
- **C** Pull from the required repository

<details><summary>Check your answer</summary>

**C · Pull from the required repository**

Keep the publishing path separate. Limit the agent to fetching the images it needs. [ECR repository permissions](https://docs.aws.amazon.com/AmazonECR/latest/userguide/repository-policies.html)

</details>

**43. The team verified a release signature and accepted the signer under its policy. Which question still needs a different check?**

- **A** Is this signature valid for the release?
- **B** Is this an approved signer?
- **C** Are there known vulnerable packages?

<details><summary>Check your answer</summary>

**C · Are there known vulnerable packages?**

Verification establishes the signing claim under your trust policy. A vulnerability scan examines known issues in the contents. [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/)

</details>

**44. A team is selecting a standard specifically for protecting payment card account data. Which one fits?**

- **A** ISO/IEC 27001
- **B** NIST CSF 2.0
- **C** PCI DSS

<details><summary>Check your answer</summary>

**C · PCI DSS**

PCI DSS sets payment account data security requirements. Confirm the systems and processes in scope for the assessment. [PCI DSS](https://www.pcisecuritystandards.org/standards/pci-dss/)

</details>

**45. Two builds used the same tag. Which reference selects the exact image content approved yesterday?**

- **A** The tag with IfNotPresent
- **B** The tag and Always pull policy
- **C** The verified image digest

<details><summary>Check your answer</summary>

**C · The verified image digest**

Pulling the tag again can select new content. A digest identifies the content that was approved. [Container images](https://kubernetes.io/docs/concepts/containers/images/)

</details>

**46. An otherwise compliant Linux Pod asks to run a privileged container. Which least restrictive standard blocks that request?**

- **A** Privileged
- **B** Baseline
- **C** Restricted only

<details><summary>Check your answer</summary>

**B · Baseline**

Baseline already disallows privileged containers. Restricted inherits those controls and adds more. [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)

</details>

**47. A network peer may alter unprotected messages. Which security property is threatened by unauthorized changes?**

- **A** Integrity
- **B** Availability
- **C** Confidentiality

<details><summary>Check your answer</summary>

**A · Integrity**

Integrity concerns tampering. TLS also supports confidentiality and peer authentication when properly configured. [OWASP TLS guidance](https://cheatsheetseries.owasp.org/cheatsheets/Transport_Layer_Security_Cheat_Sheet.html)

</details>

**48. Sora wants to compare error rates across intervals after a rollout. Which signal is the natural starting point?**

- **A** A trace of one failed request
- **B** Time-series metrics
- **C** One container’s startup log

<details><summary>Check your answer</summary>

**B · Time-series metrics**

Metrics capture measurements and changes over time. Traces can then help explain individual slow or failing requests. [Istio observability](https://istio.io/latest/docs/concepts/observability/)

</details>

**49. The same unwanted configuration returns every time a controller replaces a Pod. Which comparison is most useful?**

- **A** Desired template versus approved release
- **B** Ready Pods versus the replica count
- **C** Node restart times versus Pod age

<details><summary>Check your answer</summary>

**A · Desired template versus approved release**

The owning controller can repeatedly apply a template. Compare that source of desired state with the intended release and audit changes. [ReplicaSets](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/)

</details>

**50. The node’s kubelet HTTPS endpoint needs to check individual caller permissions against the Kubernetes API. Which control fits?**

- **A** Kubelet client certificate authentication
- **B** Kubelet webhook authorization
- **C** API audit logging at Metadata level

<details><summary>Check your answer</summary>

**B · Kubelet webhook authorization**

Webhook authorization sends an access review to the API server. Authentication establishes the caller separately. [Kubelet authentication and authorization](https://kubernetes.io/docs/reference/access-authn-authz/kubelet-authn-authz/)

</details>

## Score by stop

**[Baggage claim](issue-01-four-cs/README.md)** · 7 points · 12, 15, 26, 32, 38, 43, 45

**[Control tower](issue-02-control-tower/README.md)** · 11 points · 2, 4, 7, 10, 13, 18, 20, 30, 34, 36, 50

**[Boarding gate](issue-03-boarding-gate/README.md)** · 11 points · 1, 6, 11, 14, 16, 19, 24, 27, 33, 37, 46

**[Lost and found](issue-04-lost-found/README.md)** · 8 points · 5, 8, 17, 23, 28, 39, 47, 49

**[Flight kitchen](issue-05-flight-kitchen/README.md)** · 8 points · 3, 9, 21, 25, 29, 40, 42, 48

**[Customs](issue-06-customs/README.md)** · 5 points · 22, 31, 35, 41, 44

Compare the fraction you missed at each stop. Revisit your weakest room first.
