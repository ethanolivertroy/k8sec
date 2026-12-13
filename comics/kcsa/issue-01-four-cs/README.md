# 1 · The 4Cs of Cloud Native Security

**Baggage claim** · Overview of Cloud Native Security · 14% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

The moving tag leads Sora from a miner alert to an airport carousel. Can four suitcases fit inside each other?

[Pilot script](script.md) · [Incident analysis and sources](fact-check.md) · [Example Linux Pod](pod.yaml)

![Kube-Kat waves as Sora opens her laptop. A miner alert is about to interrupt her first release.](pages/page-01-cover.png)

![Sora deploys a web image tagged latest, running as root. A miner alert appears five minutes later. Kube-Kat climbs in through the window. What actually ran?](pages/page-02.jpg)

![On-call isolated the Pod and preserved evidence. The approved digest was A, but the deployed digest was B. A log shows the tag moved. The lab finds the miner in image B.](pages/page-03.jpg)

![Kube-Kat draws four nested layers. From outside in they are Cloud, Cluster, Container and Code. Locking a vault inside a broken castle leaves the outer wall exposed.](pages/page-04.jpg)

![At the cloud fortress Sora checks access to the EC2 node’s credentials. In the cluster she checks TLS, encryption for Secrets at rest, API permissions, Pod admission, network policy and auditing.](pages/page-05.jpg)

![A letter travels from dev to prod despite separate namespaces. API permissions and Pod traffic use different controls. Kube-Kat reminds Sora to check that the network enforces the policy.](pages/page-06.jpg)

![Choose a minimal scanned image, verify its signature, pin the approved digest and run as a non-root user. Sora will validate input, patch dependencies and keep credentials out of Git.](pages/page-07.jpg)

![Four layers slow the gremlin down. Over tea and dumplings, Kube-Kat explains how one defense can limit damage when another fails.](pages/page-08.jpg)

![At baggage claim a trunk labeled Cloud opens to reveal a Cluster case, a Container lunchbox and a Code purse. Bao, a dumpling with a boarding pass, pops out. Sora’s lunch has a flight to catch.](pages/page-09.jpg)

![Locking the purse still helps, even when the trunk is open. Name the four layers with your eyes shut. A trolley carries Kube-Kat away inside a pet carrier. “I thought it was the lounge.”](pages/page-10.jpg)

## Field notes

### Open the four bags

**1.1 · Trunk → case → box → purse**

Cloud, Cluster, Container, Code. Picture a firewall, an API permission, a non-root process and a parameterized query. Each control covers a different risk. A locked purse still travels in a stolen trunk. [The original 4Cs model](https://raw.githubusercontent.com/kubernetes/website/release-1.27/content/en/docs/concepts/security/overview.md) · [Cloud native security](https://kubernetes.io/docs/concepts/security/cloud-native-security/) · [OWASP SQL injection prevention](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html)

**1.2 · Who owns the trunk?**

In Amazon EKS, AWS runs the control plane. You still choose workload permissions. On EC2, restrict Pod access to the node’s metadata service. A workload role alone may leave the node role reachable. [Amazon EKS responsibilities](https://docs.aws.amazon.com/eks/latest/userguide/security.html) · [Amazon EKS workload roles](https://docs.aws.amazon.com/eks/latest/userguide/iam-roles-for-service-accounts.html) · [EKS identity guidance](https://docs.aws.amazon.com/eks/latest/best-practices/identity-and-access-management.html) · [EC2 instance metadata](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instancedata-data-retrieval.html)

**1.3 · A checklist in the lining**

A framework organizes security outcomes. A benchmark gives specific configuration guidance. A control does the work. Test an expected allow and an expected block to see whether a network rule is effective. [CIS Kubernetes Benchmarks](https://www.cisecurity.org/benchmark/kubernetes) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/)

### Catch the moving tag

**1.4 · Two locks, two jobs**

Namespaces scope objects. Role-based access control (RBAC) governs API operations. NetworkPolicy governs selected Pod traffic when enforced. A quota can cap resource use. Ordinary containers on a Linux host share its kernel. [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) · [Namespaces](https://kubernetes.io/docs/concepts/overview/working-with-objects/namespaces/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/) · [Linux kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/)

**1.5 · The tag can slide**

Limit who can push. A digest pins content. A signature checked against an expected identity or key ties a signer to it. Verify build provenance for the builder and inputs. A trusted signer can still ship a bug. [Amazon ECR tag settings](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-tag-mutability.html) · [Container images](https://kubernetes.io/docs/concepts/containers/images/) · [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/) · [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance)

**1.6 · The recipe inside**

Scan dependencies and rebuild after fixes. Run with only the permissions the app needs. Keep credentials out of source control. Bind SQL values as parameters so user input stays data. TLS protects the trip. [Cloud native security](https://kubernetes.io/docs/concepts/security/cloud-native-security/) · [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/) · [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) · [OWASP SQL injection prevention](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html) · [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/)

### Which bag is yours?

**1.2 · Who patches the guest OS?**

For a VM on infrastructure as a service (IaaS), you typically do. With platform as a service (PaaS) the provider handles the OS. With software as a service (SaaS) you use the app. You still manage your data and accounts. [Cloud service models](https://learn.microsoft.com/en-us/azure/security/fundamentals/shared-responsibility)

**1.4 · One plane or two?**

Ordinary Linux containers on the same host can have separate views of the system while sharing its kernel. A virtual machine (VM) boots its own guest kernel. You can run many containers inside one VM. What do they share? [Containers and VMs](https://docs.docker.com/learn/content/what-is-a-container/) · [Linux isolation](https://docs.docker.com/engine/security/)

**1.6 · Three checks at check-in**

Static application security testing (SAST) inspects code. Dynamic application security testing (DAST) examines a running app. Software composition analysis (SCA) inventories dependencies and can flag known flaws. [Static code analysis](https://community.owasp.org/controls/Static_Code_Analysis) · [Dynamic testing](https://docs.gitlab.com/user/application_security/dast/) · [Composition analysis](https://owasp.org/projects/dependency-check)

### Case file · Read a Linux Pod

Which choices are Pod-wide and which are per container?

*Excerpts for comparison.*

**Pod defaults**

```yaml
automountServiceAccountToken: false
securityContext:
  runAsNonRoot: true
  runAsUser: 10001
  seccompProfile:
    type: RuntimeDefault
```

Skip the automatic API token mount. Set a nonzero user and use the runtime’s default syscall filter. [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) · [Service accounts](https://kubernetes.io/docs/concepts/security/service-accounts/) · [Linux kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/)

**One container**

```yaml
securityContext:
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities:
    drop: ["ALL"]
```

Container settings override overlapping Pod defaults. A read-only root filesystem still allows writes to writable mounted volumes. [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/) · [Volumes and emptyDir](https://kubernetes.io/docs/concepts/storage/volumes/) · [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)

## Memory walk

![Trunk · Suitcase · Lunchbox · Purse](pages/postcard.jpg)

Feel the carousel tug at your shoes. Pop open the four bags. Name each C from the outside in. What stays exposed when you lock only the purse?

1. Which layer controls the node’s cloud role?
2. What did the lab prove that the changed tag didn’t?
3. How could two separate namespaces still exchange traffic?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “I packed light. Then I nested.”

1. Cloud, Cluster, Container, Code. The node’s role sits in Cloud. Scope workload credentials and limit access to the node role.
2. The lab found a miner inside image B. A changed tag alone only shows the reference moved.
3. Namespaces alone leave ordinary Pod traffic open. Check enforced ingress and egress policies.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. Kube-Kat signs image A. Which registry setting stops the team from overwriting its existing release tag?**

- **A** Require a signature at admission
- **B** Make release tags immutable
- **C** Scan every push for known vulnerabilities

<details><summary>Check your answer</summary>

**B · Make release tags immutable**

Lock the release tag at the registry. A signature lets a verifier check a specific image against a trusted key or identity. Signing alone leaves the registry’s write permissions unchanged. [Amazon ECR · Tag immutability](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-tag-mutability.html)

</details>

**2. Sora’s app on an EC2 worker needs one S3 bucket. Which design limits its AWS permissions and access to the node role?**

- **A** Give the node role access to every bucket
- **B** Put the app in its own Kubernetes namespace
- **C** Use a scoped workload role and restrict access to node metadata

<details><summary>Check your answer</summary>

**C · Use a scoped workload role and restrict access to node metadata**

Give the workload only the S3 actions it needs. On EKS, a Pod that can access an unrestricted EC2 metadata service may also get the node role’s credentials. Check host-networked Pods separately. [Amazon EKS · IAM roles for service accounts](https://docs.aws.amazon.com/eks/latest/userguide/iam-roles-for-service-accounts.html)

</details>

**3. Sora finds base64 data in a Secret manifest. What does that tell her about how the API server stores it in etcd?**

- **A** She needs to check the cluster’s encryption settings
- **B** The API server must have encrypted it
- **C** The API server must have stored it unencrypted

<details><summary>Check your answer</summary>

**A · She needs to check the cluster’s encryption settings**

Base64 encodes bytes for the manifest. Upstream Kubernetes defaults to unencrypted storage in etcd. A provider or operator can enable encryption. Check the configuration and whether older records were rewritten. [Kubernetes · Encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)

</details>

**4. Dev allows egress. Enforced NetworkPolicies isolate the prod database Pod for ingress and allow no traffic from dev. Can a dev Pod open a new TCP connection?**

- **A** No, because the destination also needs to allow ingress
- **B** Yes, because dev allows egress
- **C** Yes, if dev has permission to read Pods

<details><summary>Check your answer</summary>

**A · No, because the destination also needs to allow ingress**

The source must allow egress and the destination must allow ingress. Combine all matching allows for each direction. RBAC governs Kubernetes API actions. It cannot open the database port. [Kubernetes · Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

</details>

**5. Every new Pod must carry a custom team label. Which control can reject Pods that lack it?**

- **A** Pod Security Admission enforcing the Restricted standard
- **B** A ValidatingAdmissionPolicy with a matching Deny binding
- **C** A ResourceQuota for each team

<details><summary>Check your answer</summary>

**B · A ValidatingAdmissionPolicy with a matching Deny binding**

A validation rule can check for the team label at admission. Pod Security Admission checks defined Pod Security Standards. Quotas constrain resource use. Neither expresses this custom rule. [Kubernetes · Validating admission policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/)

</details>

**6. Sora’s app joins a search term directly into a SQL query. Which change keeps the value separate from the query instructions?**

- **A** Run the container under a non-root user
- **B** Use TLS for the database connection
- **C** Bind the search term as a parameter

<details><summary>Check your answer</summary>

**C · Bind the search term as a parameter**

Bind values through the database driver so the query structure stays fixed. TLS protects data in transit. A non-root user limits process privileges. Neither changes how the database interprets SQL. [OWASP · SQL injection prevention](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 1.1 · The 4Cs of Cloud Native Security | [1](pages/page-01-cover.png), [4](pages/page-04.jpg), [8](pages/page-08.jpg), [9](pages/page-09.jpg), [10](pages/page-10.jpg) | 12 |
| 1.2 · Cloud Provider and Infrastructure Security | [5](pages/page-05.jpg) | 15 |
| 1.3 · Controls and Frameworks | [5](pages/page-05.jpg) | 38 |
| 1.4 · Isolation Techniques | [6](pages/page-06.jpg) | 32 |
| 1.5 · Artifact Repository and Image Security | [2](pages/page-02.jpg), [3](pages/page-03.jpg), [7](pages/page-07.jpg) | 43, 45 |
| 1.6 · Workload and Application Code Security | [2](pages/page-02.jpg), [7](pages/page-07.jpg) | 26 |

[Back to Flight 43](../README.md)
