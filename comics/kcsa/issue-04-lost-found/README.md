# 4 · The Bag That Came Back

**Lost and found** · Kubernetes Threat Model · 16% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

A mustachioed suitcase keeps coming back. Sora has to follow the evidence before the terminal fills with rubber ducks.

![The suitcase springs back like a boomerang. Detective Kube-Kat finds three identical suspects and a flood of ducks.](pages/page-01.jpg)

![Sora returns a mustachioed bag but another bounces through the hatch. Is it persistence or a controller doing its job? Even Bao has a mustache now.](pages/page-02.jpg)

![Protect passenger data. Draw its path from the passenger to the API and storage. Mark where trust changes. Who may cross, and what may they do? Bao wants to claim an emotional support pudding.](pages/page-03.jpg)

![A ReplicaSet replaces missing Pods. Check owner and template against approved state and audit events. Beneath the mustache there is a picture of a duck. The gremlin ordered one.](pages/page-04.jpg)

![An avalanche of rubber ducks jams the belt. Nobody else can get a bag. A ResourceQuota can limit object counts in the namespace. “Ten ducks. After that, apply in writing.”](pages/page-05.jpg)

![Requests help the scheduler place Pods. Limits constrain use. On Linux, a CPU limit can throttle and memory excess can result in termination. “So much for my memory palace!”](pages/page-06.jpg)

![A duck sprouts robot legs. Investigate an unexpected process. Limit its powers with a non-root user, fewer capabilities and seccomp to filter system calls. Personal calls are on your own time.](pages/page-07.jpg)

![A gremlin listens in on two ducks. NetworkPolicy can limit who connects. Use TLS and verify the peer to protect messages. The gremlin hears hold music.](pages/page-08.jpg)

![Bao wanted the bathroom but received a master key. Review indirect access that could confer more privileges. Listing Secrets can expose their contents. A duck worries about its love letters.](pages/page-09.jpg)

![The approved order says three bags. They’re triplets! Recall the line, the returning bag and the flood. A single duck runs into the flight kitchen. Bao shouts, “We have a runaway ingredient!”](pages/page-10.jpg)

## Field notes

### Follow the claim ticket

**4.1 · Draw a boundary**

Sketch the client, API server and etcd. Mark where control or trust changes. For each arrow ask what could leak, change or stop. That’s CIA — confidentiality, integrity and availability. Choose and test a control for each risk. [Microsoft data flow diagrams](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-getting-started) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/) · [API request stages](https://kubernetes.io/docs/concepts/security/controlling-access/) · [Operating etcd](https://kubernetes.io/docs/tasks/administer-cluster/configure-upgrade-etcd/) · [NIST information security glossary](https://csrc.nist.gov/glossary/term/information_security)

**4.2 · The case comes back**

Persistence means unwanted access or effects survive a restart or cleanup. A returning Pod alone proves little. A ReplicaSet may simply replace a missing replica. Check the owner, template, trusted release and audit history. [ReplicaSets](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/) · [Owners and dependents](https://kubernetes.io/docs/concepts/overview/working-with-objects/owners-dependents/) · [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) · [Deployments](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/)

**4.4 · An unexpected process**

A bug or untrusted image can let unwanted code run with the app’s permissions. Investigate unexpected behavior. Follow the incident plan to contain the workload and preserve evidence. Review its identity, mounts and reachable services. [EKS Pod security](https://aws.github.io/aws-eks-best-practices/security/docs/pods/) · [EKS incident response](https://aws.github.io/aws-eks-best-practices/security/docs/incidents/) · [Application security checklist](https://kubernetes.io/docs/concepts/security/application-security-checklist/) · [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/)

### No room for passengers

**4.3 · An avalanche of ducks**

Denial of service harms availability. A ResourceQuota can cap total requests or object counts in a namespace. A LimitRange can set defaults and bounds per container. Neither guarantees spare network bandwidth. [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/) · [Limit ranges](https://kubernetes.io/docs/concepts/policy/limit-range/) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)

**4.3 · Reserve a seat, set a limit**

The scheduler considers resource requests. On Linux, CPU limits can throttle usage. Exceeding memory limits can lead to an out-of-memory kill. Enforcement can be reactive. A request by itself is no usage ceiling. [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)

**4.3 · Keep the tower responsive**

API Priority and Fairness classifies requests and allocates concurrency among priority levels. During overload, requests may queue or be rejected. This protects API responsiveness. Use workload-level budgets for the ducks. [API priority and fairness](https://kubernetes.io/docs/concepts/cluster-administration/flow-control/) · [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/)

### Three different locks

**4.5 · The party line**

A network observer could read or alter unprotected traffic. NetworkPolicy can limit reachability. TLS with peer verification protects traffic in transit. Mutual TLS authenticates both peers. Still check permissions for each action. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [OWASP TLS guidance](https://cheatsheetseries.owasp.org/cheatsheets/Transport_Layer_Security_Cheat_Sheet.html) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)

**4.6 · The filing cabinet**

Reading Secrets through the API can expose their contents even if encrypted in etcd. Review get, list and watch. Also review who can create workloads that consume Secrets. Protect backups and keep values out of logs. [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) · [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) · [Operating etcd](https://kubernetes.io/docs/tasks/administer-cluster/configure-upgrade-etcd/)

**4.7 · A key that opens more keys**

Privilege escalation gains rights beyond the original grant. Minimize powerful role bindings and service accounts. On Linux, drop unneeded capabilities. Seccomp filters system calls. AppArmor and SELinux enforce additional access rules. [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) · [Linux kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/) · [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/)

### What can that key open?

**4.1 · Two meanings of namespace**

A Kubernetes namespace groups API objects such as Pods. Linux namespaces can isolate views of processes and networks. Control groups (cgroups) account for and limit resources. A name on a suitcase cannot cap its weight. [Namespaces](https://kubernetes.io/docs/concepts/overview/working-with-objects/namespaces/) · [Linux isolation](https://docs.docker.com/engine/security/) · [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)

**4.7 · Three kinds of power**

A Linux user ID identifies a process user. Capabilities divide up privileges. A privileged container gets broad power and can override hardening such as seccomp. Check the user, capabilities and privileged flag separately. [Linux kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/) · [Pod and container security contexts](https://kubernetes.io/docs/tasks/configure-pod-container/security-context/)

**4.6 · Follow the spare keys**

A role may lack permission to read Secrets directly, yet permission to create workloads can expose mounted data and powerful service accounts. Review indirect access. Separate trust levels and limit who may create workloads. [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) · [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)

### Case file · Stop the duck flood

Which fragment limits the total number of Jobs? Which one supplies a per-container default?

*Excerpts for comparison.*

**ResourceQuota**

```yaml
spec:
  hard:
    count/jobs.batch: "10"
```

This quota caps the namespace at ten Job objects. Completed Jobs still count while their objects exist. [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/)

**LimitRange**

```yaml
spec:
  limits:
    - type: Container
      default:
        cpu: 500m
```

This sets a default CPU limit for a new container without one. It leaves the number of Jobs unconstrained. [Limit ranges](https://kubernetes.io/docs/concepts/policy/limit-range/) · [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)

## Memory walk

![Dotted line · Boomerang bag · Duck flood · Master key](pages/postcard.jpg)

Straddle the dotted line. Dodge the mustache flying back from the ticket printer. Waddle through squeaking ducks to a telephone, a filing cabinet and an enormous key.

1. Where does trust change on a trip from a phone to the API?
2. A deleted Pod comes back. What could explain this?
3. Which problem does a duck quota address? What does it leave exposed?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “The bag got a better mustache every time it came back.”

1. The API receives input from a separate trust zone. Verify the server, authenticate the caller and authorize each operation.
2. A ReplicaSet might just be maintaining its count. Compare the owner, desired state and audit trail with approved changes.
3. A count quota limits exhaustion by those objects. It won’t encrypt traffic or take away a master key.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. A data flow diagram shows requests arriving from outside the team’s control. What should the dotted trust boundary highlight?**

- **A** A change in trust assumptions
- **B** A new availability zone by definition
- **C** The version of the API

<details><summary>Check your answer</summary>

**A · A change in trust assumptions**

The line marks a change of trust or control. Evaluate identity, permissions and protection for the data crossing it. [Microsoft data flow diagrams](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-getting-started)

</details>

**2. A deleted Pod returns under a ReplicaSet. Which conclusion fits that evidence alone?**

- **A** The image is certainly compromised
- **B** A new persistent volume appeared
- **C** Normal reconciliation could explain it

<details><summary>Check your answer</summary>

**C · Normal reconciliation could explain it**

ReplicaSets maintain a count. Inspect the owner and template before mistaking expected behavior for persistence. [ReplicaSets](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/)

</details>

**3. How should a team cap the total number of Jobs in one namespace?**

- **A** Give each container a CPU request
- **B** Set a ResourceQuota for Job count
- **C** Set a default memory limit

<details><summary>Check your answer</summary>

**B · Set a ResourceQuota for Job count**

An object-count quota can restrict Jobs in the namespace. Per-container resource values answer a different question. [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/)

</details>

**4. An application must limit the Linux system calls its processes can make. Pick the most direct control.**

- **A** A read-only root filesystem
- **B** A seccomp profile
- **C** A RoleBinding

<details><summary>Check your answer</summary>

**B · A seccomp profile**

Seccomp filters system calls. A RoleBinding controls API permissions. A read-only root filesystem limits writes to that filesystem. [Linux kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/)

</details>

**5. A team removes get on Secrets but keeps list. What concern remains?**

- **A** Listing can return Secret contents
- **B** List grants only access to names
- **C** Encryption at rest prevents listing

<details><summary>Check your answer</summary>

**A · Listing can return Secret contents**

List access may return the objects with their data. Review list and watch alongside get. [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/)

</details>

**6. Two authorized Pods exchange sensitive data. What protects the conversation against a network observer?**

- **A** A namespace label
- **B** An ingress allow rule alone
- **C** TLS with peer verification

<details><summary>Check your answer</summary>

**C · TLS with peer verification**

The network rule limits connections. Correctly configured TLS protects the data in transit and verifies the intended endpoint. [OWASP TLS guidance](https://cheatsheetseries.owasp.org/cheatsheets/Transport_Layer_Security_Cheat_Sheet.html)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 4.1 · Kubernetes Trust Boundaries and Data Flow | [3](pages/page-03.jpg), [10](pages/page-10.jpg) | 39 |
| 4.2 · Persistence | [1](pages/page-01.jpg), [2](pages/page-02.jpg), [4](pages/page-04.jpg), [10](pages/page-10.jpg) | 49 |
| 4.3 · Denial of Service | [1](pages/page-01.jpg), [5](pages/page-05.jpg), [6](pages/page-06.jpg), [10](pages/page-10.jpg) | 8, 28 |
| 4.4 · Malicious Code Execution and Compromised Applications in Containers | [7](pages/page-07.jpg) | 23 |
| 4.5 · Attacker on the Network | [8](pages/page-08.jpg) | 47 |
| 4.6 · Access to Sensitive Data | [9](pages/page-09.jpg) | 17 |
| 4.7 · Privilege Escalation | [9](pages/page-09.jpg) | 5 |

[Back to Flight 43](../README.md)
