# 3 · The Gate That Said No

**Boarding gate** · Kubernetes Security Fundamentals · 22% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

The gremlin has a valid passport, a real ticket and a suitcase the size of a piano. Which check sends it packing?

![A gremlin tries to bring an entire piano through the gate. “It fits if I sit on it!”](pages/page-01.jpg)

![Bao parachutes into Sora’s arms. Authentication checks the gremlin’s passport. Authorization checks the ticket. Admission checks whether the proposed Pod fits the rules. The piano hits the bag sizer. “It folds.”](pages/page-02.jpg)

![A ticket to get Pods at Gate A cannot delete Pods at Gate B. A RoleBinding can use a ClusterRole within its namespace. Get is a different verb from delete. Bao plays a different key.](pages/page-03.jpg)

![Admission can change or reject a Pod create request. An ordinary list still needs authorization and bypasses admission. The gremlin brought one pianist and a plus eighty-eight.](pages/page-04.jpg)

![Three arches show Pod Security Standards. Privileged imposes no restrictions. Baseline blocks privileged containers. Restricted adds requirements such as non-root execution. The orchestra is now one tiny triangle.](pages/page-05.jpg)

![Three identical cats demonstrate Pod Security Admission. Warn alerts the user, audit makes a note and enforce rejects a violating Pod. “I’d like to change cats.”](pages/page-06.jpg)

![The gremlin’s clear safe is labeled Base64. That is encoding. Configure encryption at rest and restrict access through the API. Bao puts a transparent dome on the pudding. “I encrypted your pudding.”](pages/page-07.jpg)

![Bao is a packet. Source egress allows departure but destination ingress blocks arrival. Check both directions and the implementation that enforces the policies. “Please send a postcard next time.”](pages/page-08.jpg)

![The piano is missing. At Metadata level an API audit event can show who, when and what action, without request or response bodies. The suitcase sprouts a mustache. It is going undercover.](pages/page-09.jpg)

![Picture a passport, ticket and bag sizer. Name all three checks. Which one does a normal GET skip? The suitcase whistles its way to Lost and Found as the gremlin chases it with a shaving brush.](pages/page-10.jpg)

## Field notes

### Before the piano fits

**3.3 · Passport · authentication (AuthN)**

Who made the request? A rejected token can mean HTTP 401. Client certificates or tokens can establish identity. A ServiceAccount identifies a workload. Prefer short-lived tokens. Skip the automatic mount when unused. [API request stages](https://kubernetes.io/docs/concepts/security/controlling-access/) · [API authentication](https://kubernetes.io/docs/reference/access-authn-authz/authentication/) · [Service accounts](https://kubernetes.io/docs/concepts/security/service-accounts/)

**3.4 · Ticket · authorization (AuthZ)**

May this subject perform this verb on this resource here? Authorization denial returns HTTP 403. RBAC permissions add up. A Role is namespaced. A ClusterRole can also cover cluster resources. Bind rules to subjects. [Authorization decisions](https://kubernetes.io/docs/reference/access-authn-authz/authorization/) · [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

**3.4 · The gate on the ticket**

A RoleBinding can use a Role in its own namespace or a ClusterRole. The grants apply only within that namespace. A ClusterRoleBinding grants across the cluster. Admission follows authorization for writes. Reads skip it. [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/) · [API request stages](https://kubernetes.io/docs/concepts/security/controlling-access/) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/)

### Three sizes, three reactions

**3.1 · Standards · the size chart**

Privileged is unrestricted. Baseline blocks privileged containers. Restricted adds more. On Linux, run as non-root, forbid privilege escalation, set RuntimeDefault or Localhost seccomp and drop ALL capabilities. Only NET_BIND_SERVICE may be added back. [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)

**3.2 · Admission · the staff**

Namespace labels choose Pod Security Admission (PSA) modes, levels and versions. Enforce rejects violating Pods. Warn tells the user. Audit adds an audit annotation. Different modes can run together at different levels. [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/)

**3.2 · The piano still won’t board**

A Deployment can be accepted while its Pods fail enforcement. Warn and audit can check the template early. Enforce applies to the actual Pods. Older PodSecurityPolicy was removed in Kubernetes 1.25. [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/) · [PodSecurityPolicy removal](https://kubernetes.io/docs/concepts/security/pod-security-policy/)

### The transparent safe

**3.5 · Treat every copy as sensitive**

Base64 in Secret data is reversible encoding. Upstream Kubernetes defaults to unencrypted Secret storage in etcd. Check your cluster. Configure encryption, protect keys and rewrite old data. Limit get, list and watch. [Kubernetes Secrets](https://kubernetes.io/docs/concepts/configuration/secret/) · [Secret handling](https://kubernetes.io/docs/concepts/security/secrets-good-practices/) · [Encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)

**3.7 · Who moved the piano?**

An audit policy chooses what to record. First matching rule wins. None skips the event. Metadata records details such as user, verb and time. Request adds the request body. RequestResponse adds the response body too. [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/)

**3.7 · The log needs a lock**

Body logging can put sensitive data into a second store. Use Metadata for sensitive resources where appropriate. Protect the audit backend. API auditing and application logs answer different questions. [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/) · [Container logging](https://kubernetes.io/docs/concepts/cluster-administration/logging/)

### Two turnstiles

**3.6 · Separate gates**

A namespace scopes names and permissions. It supplies no automatic network wall. Limit API rights, apply resource quotas and use an enforcing network implementation. Consider a separate cluster for stronger tenant separation. [Namespaces](https://kubernetes.io/docs/concepts/overview/working-with-objects/namespaces/) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/)

**3.8 · One direction at a time**

By default, Pods are open in each direction. Policies isolate selected Pods for ingress, egress or both. Allows add together. For ordinary Pod traffic, both source egress and destination ingress must permit the connection. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

**3.8 · One line or two?**

Inside one peer, namespaceSelector and podSelector mean matching Pods IN matching namespaces. As separate peers they mean OR. A podSelector alone in a peer matches Pods in the policy’s namespace. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

### The small print

**3.3 · Passenger or crew?**

Kubernetes has no API object for a regular human user. A ServiceAccount is a namespaced object for a workload. Prefer short-lived projected tokens. The kubelet refreshes them. Clients should reload the tokens. [API authentication](https://kubernetes.io/docs/reference/access-authn-authz/authentication/) · [Service accounts](https://kubernetes.io/docs/concepts/security/service-accounts/) · [Bound tokens](https://kubernetes.io/docs/reference/access-authn-authz/service-accounts-admin/) · [Client refresh](https://docs.aws.amazon.com/eks/latest/userguide/service-accounts.html)

**3.4 · Who checks your ticket?**

RBAC grants rights through roles and bindings. ABAC uses policies based on attributes. The Node authorizer handles kubelet requests. Webhook authorization asks an external service. Admission webhooks check eligible requests later. [Authorization decisions](https://kubernetes.io/docs/reference/access-authn-authz/authorization/) · [Node authorization](https://kubernetes.io/docs/reference/access-authn-authz/node/) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/)

**3.5 · A key changed at the gate**

Use a ConfigMap for ordinary settings and a Secret for sensitive ones. Secret volume files usually update after a delay. A subPath mount misses automated updates. A Secret in an environment variable needs a container restart to refresh. [ConfigMaps](https://kubernetes.io/docs/concepts/configuration/configmap/) · [Kubernetes Secrets](https://kubernetes.io/docs/concepts/configuration/secret/) · [Secret delivery](https://kubernetes.io/docs/tasks/inject-data-application/distribute-credentials-secure/)

### Case file · One dash, two guest lists

Compare these ingress peers in a NetworkPolicy in the gate namespace. Look at the second dash.

*Excerpts for comparison.*

**One peer · both selectors**

```yaml
from:
  - namespaceSelector:
      matchLabels: {team: air}
    podSelector:
      matchLabels: {role: web}
```

This peer selects web Pods only in namespaces labeled team=air. Both selectors must match. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

**Two peers · either matches**

```yaml
from:
  - namespaceSelector:
      matchLabels: {team: air}
  - podSelector:
      matchLabels: {role: web}
```

All Pods in air namespaces qualify. So do web Pods in gate. These peers express alternatives. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

## Memory walk

![Passport · Ticket · Piano in the bag sizer](pages/postcard.jpg)

Stand at the gate. Show a passport, hand over a ticket and drop that piano in the bag sizer. Now imagine walking back through the two turnstiles as a packet.

1. For a typical request to create a Pod, name the three checks in order.
2. A Pod violates Restricted in warn mode alone. What happens?
3. How can the source allow the trip while the packet still gets stuck?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “The piano is carry-on. I checked my dignity.”

1. Authentication identifies you. Authorization checks the action. Admission checks the Pod request. Ordinary reads skip admission.
2. Pod Security Admission warns the requester. That mode alone leaves the Pod eligible for admission.
3. An isolated destination can still block ingress. Check source egress and destination ingress for this connection.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. A valid identity may create Pods, yet one Pod violates an enforced standard. Which check turns it away?**

- **A** Authentication
- **B** Authorization
- **C** Admission

<details><summary>Check your answer</summary>

**C · Admission**

The passport and ticket passed. Pod Security Admission rejects a Pod that violates the enforced level, absent an exemption. [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/)

</details>

**2. A RoleBinding in gate-a uses a ClusterRole that grants list on Pods. What does this binding grant?**

- **A** List Pods in gate-a
- **B** List Pods everywhere
- **C** Get individual Pods anywhere

<details><summary>Check your answer</summary>

**A · List Pods in gate-a**

The binding scopes the grant to gate-a. The ClusterRole is reusable. The verb is list. [RBAC authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

</details>

**3. A namespace enforces Baseline and warns at Restricted. A Pod meets Baseline only. What does PSA do?**

- **A** Rejects it with no warning
- **B** Warns and allows it
- **C** Rejects it for failing Restricted

<details><summary>Check your answer</summary>

**B · Warns and allows it**

Warn shows the stricter violation. The Pod meets the enforced level. Other admission checks can still apply. [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/)

</details>

**4. An auditor needs actor, verb and time for Secret requests without recording bodies. Pick the least detailed suitable level.**

- **A** Request
- **B** None
- **C** Metadata

<details><summary>Check your answer</summary>

**C · Metadata**

Metadata records the request details while avoiding request and response bodies. None would omit the event. [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/)

</details>

**5. Existing Secrets are unencrypted in etcd. Which change brings those records under API server encryption at rest?**

- **A** Enable encryption for new writes only
- **B** Enable encryption and rewrite them
- **C** Require TLS for the etcd connection

<details><summary>Check your answer</summary>

**B · Enable encryption and rewrite them**

The encryption configuration applies on writes. Existing records need rewriting. TLS protects the connection during transfer. [Encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)

</details>

**6. A peer has both a namespaceSelector and a podSelector in one entry. What matches?**

- **A** Selected Pods in selected namespaces
- **B** Every Pod in either set
- **C** All Pods in the policy’s namespace

<details><summary>Check your answer</summary>

**A · Selected Pods in selected namespaces**

In one peer the selectors intersect. Separate entries are alternatives and can permit much more traffic. [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 3.1 · Pod Security Standards | [5](pages/page-05.jpg) | 11, 46 |
| 3.2 · Pod Security Admissions | [6](pages/page-06.jpg) | 6 |
| 3.3 · Authentication | [1](pages/page-01.jpg), [2](pages/page-02.jpg), [10](pages/page-10.jpg) | 24 |
| 3.4 · Authorization | [1](pages/page-01.jpg), [2](pages/page-02.jpg), [3](pages/page-03.jpg), [4](pages/page-04.jpg), [10](pages/page-10.jpg) | 14, 37 |
| 3.5 · Secrets | [7](pages/page-07.jpg) | 16 |
| 3.6 · Isolation and Segmentation | [8](pages/page-08.jpg) | 27 |
| 3.7 · Audit Logging | [9](pages/page-09.jpg) | 1 |
| 3.8 · Network Policy | [8](pages/page-08.jpg) | 19, 33 |

[Back to Flight 43](../README.md)
