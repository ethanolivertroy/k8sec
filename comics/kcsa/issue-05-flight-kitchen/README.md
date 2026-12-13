# 5 · Who Signed My Lunch?

**Flight kitchen** · Platform Security · 16% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

The crew needs to verify a sandwich, identify two cooks and explain why a perfectly signed lunch is squeaking.

![Kube-Kat presents a handsome signed sandwich. A rubber duck peeks out of it.](pages/page-01.jpg)

![A sandwich bears a seal verified against the approved chef’s key. A duck squeaks from between the layers. A valid signature is no guarantee of safe contents. “Today’s special is a quacker club.”](pages/page-02.jpg)

![Two sandwiches wear the same tag. A digest identifies content. Verify provenance for builder and inputs, then scan for known vulnerabilities. The cucumber is just a little pickled.](pages/page-03.jpg)

![The registry fridge is stocked with images. Give consumers the pull access they need and limit who can publish. The gremlin points to the fridge door. “Then why does it say push?”](pages/page-04.jpg)

![Two cooks show each other ID. A service mesh can use mutual TLS to authenticate both peers and encrypt traffic. Check coverage and permissions. Bao paid six dollars for the photo.](pages/page-05.jpg)

![A certificate authority signs a certificate binding an identity to a public key. Keep the private key secret. Check trust, validity and the expected identity. Bao’s baby photo has expired.](pages/page-06.jpg)

![Metrics quantify how many orders are slow. Logs record events. A trace follows one order to the gremlin napping on a ladle. “I’m a slow cooker.”](pages/page-07.jpg)

![A Service helps clients reach changing backends. An Ingress controller can route web requests to Services. Check exposure before opening the airplane kitchen window.](pages/page-08.jpg)

![Mutation can add a default. Validation can reject a violation without editing it. The gremlin brandishes a stamp. Can it make the lunch compliant? Time for customs.](pages/page-09.jpg)

![Visualize the seal, badge and bell. What did the signature prove? Who is on the other end? Where did the request go? A river of ducks rushes through customs holding stamps from duty-free.](pages/page-10.jpg)

## Field notes

### Check the ingredients

**5.1 · Seal, label and receipt**

Pin a digest. Verify the signature against the expected key or identity and issuer. Verify provenance for this artifact, including builder and inputs. Scan packages for known vulnerabilities with a tool such as Trivy. Fix and rebuild. [Container images](https://kubernetes.io/docs/concepts/containers/images/) · [Sigstore verification](https://docs.sigstore.dev/cosign/verifying/verify/) · [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance) · [Amazon ECR scanning](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-scanning.html) · [Trivy vulnerability scanner](https://trivy.dev/docs/latest/scanner/vulnerability/) · [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/)

**5.2 · Who stocks the fridge?**

A registry hosts repositories of images. Separate permission to push from permission to pull. Restrict changes to release tags. For a private registry, a Pod can reference imagePullSecrets in its own namespace. [Amazon ECR tag settings](https://docs.aws.amazon.com/AmazonECR/latest/userguide/image-tag-mutability.html) · [ECR repository permissions](https://docs.aws.amazon.com/AmazonECR/latest/userguide/repository-policies.html) · [Pulling from private registries](https://kubernetes.io/docs/tasks/configure-pod-container/pull-image-private-registry/) · [Container images](https://kubernetes.io/docs/concepts/containers/images/)

**5.7 · Inspect at the counter**

A policy can require image verification. Mutation may change a matching request. Validation can reject it without editing. A ValidatingAdmissionPolicy uses Common Expression Language (CEL) rules. A binding sets scope and actions. [Sigstore policy controller](https://docs.sigstore.dev/policy-controller/overview/) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/) · [Validating admission policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/)

### Check both cooks

**5.5 · Public key infrastructure**

A certificate authority (CA) signs certificates. A certificate can link a public key to a service identity. Check the trusted chain, validity period and expected identity. Protect private keys, especially the CA’s signing key. Rotate before expiry. [PKI certificates and requirements](https://kubernetes.io/docs/setup/best-practices/certificates/) · [IETF X.509 validation](https://www.rfc-editor.org/rfc/rfc5280.html) · [IETF service identity checks](https://www.rfc-editor.org/rfc/rfc9525.html) · [OWASP TLS guidance](https://cheatsheetseries.owasp.org/cheatsheets/Transport_Layer_Security_Cheat_Sheet.html)

**5.4 · The service mesh**

A mesh such as Istio can manage identity, traffic policy and telemetry. With mutual Transport Layer Security (mTLS) both peers authenticate. Authorization policy decides which calls to allow. Confirm which traffic the mesh covers. [Istio security model](https://istio.io/latest/docs/concepts/security/) · [Kubernetes multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/) · [Istio observability](https://istio.io/latest/docs/concepts/observability/)

**5.4 · Read the fine print**

In Istio, PERMISSIVE can accept plaintext as well as mesh mTLS. STRICT requires mTLS for covered traffic. Check scopes and exceptions. A valid peer certificate alone does not entitle the caller to every operation. [Istio security model](https://istio.io/latest/docs/concepts/security/) · [Istio PeerAuthentication](https://istio.io/latest/docs/reference/config/security/peer_authentication/)

### Follow one order

**5.6 · Find the kitchen**

A normal ClusterIP Service provides an internal virtual IP and can direct traffic to changing backends. DNS helps clients find the Service. A headless Service has no cluster IP. Check external exposure for NodePort and LoadBalancer. [Kubernetes Services](https://kubernetes.io/docs/concepts/services-networking/service/) · [DNS for Services and Pods](https://kubernetes.io/docs/concepts/services-networking/dns-pod-service/)

**5.6 · Find the front door**

An Ingress describes HTTP or HTTPS routing to backends. It needs a controller to implement those rules. Check TLS termination and the next hop separately. Restrict reachability between workloads with enforced NetworkPolicies. [Kubernetes Ingress](https://kubernetes.io/docs/concepts/services-networking/ingress/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

**5.3 · Why is the soup late?**

Metrics quantify behavior such as error rate or latency. Logs capture events. A trace links spans for a request as it moves through services. Correlate signals with deployments and API audit events before assigning a cause. [OpenTelemetry signals](https://opentelemetry.io/docs/concepts/signals/) · [Kubernetes observability](https://kubernetes.io/docs/concepts/cluster-administration/observability/) · [Istio observability](https://istio.io/latest/docs/concepts/observability/) · [Auditing](https://kubernetes.io/docs/tasks/debug/debug-cluster/audit/)

### Before the lunch rush

**5.5 · Request, approve, sign**

A certificate signing request (CSR) carries a public key. Keep the matching private key secret. In Kubernetes, an approver can approve a CSR. A signer must still issue the certificate. A stamped order is no sandwich. [Kubernetes CSRs](https://kubernetes.io/docs/reference/access-authn-authz/certificate-signing-requests/) · [Managing TLS certificates](https://kubernetes.io/docs/tasks/tls/managing-tls-in-a-cluster/) · [PKCS #10 requests](https://www.rfc-editor.org/rfc/rfc2986.html)

**5.6 · Can I reach the kitchen?**

DNS resolves the name. A Service can direct the connection. NetworkPolicy can limit reachability. TLS can authenticate the server and protect the exchange. A menu that loads is no proof that every diner may place orders. [DNS for Services and Pods](https://kubernetes.io/docs/concepts/services-networking/dns-pod-service/) · [Kubernetes Services](https://kubernetes.io/docs/concepts/services-networking/service/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [OWASP TLS guidance](https://cheatsheetseries.owasp.org/cheatsheets/Transport_Layer_Security_Cheat_Sheet.html) · [Istio PeerAuthentication](https://istio.io/latest/docs/reference/config/security/peer_authentication/)

**5.7 · Which admission rule?**

LimitRanger can supply resource defaults and enforce bounds. ResourceQuota checks aggregate budgets. Pod Security Admission checks the Pod Security Standards. A custom team label needs a separate policy. [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/) · [Limit ranges](https://kubernetes.io/docs/concepts/policy/limit-range/) · [ResourceQuota](https://kubernetes.io/docs/concepts/policy/resource-quotas/) · [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/) · [Validating admission policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/)

### Case file · When the bell goes silent

A matching validating webhook times out. How does its failure policy affect the request?

*Excerpts for comparison.*

**Close on a call error**

```yaml
failurePolicy: Fail
timeoutSeconds: 2
```

A timeout rejects the request. This protects the rule during outages but can disrupt legitimate work. Keep checks narrow and fast. [Dynamic admission control](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/) · [Admission webhook guidance](https://kubernetes.io/docs/concepts/cluster-administration/admission-webhooks-good-practices/)

**Continue on a call error**

```yaml
failurePolicy: Ignore
timeoutSeconds: 2
```

The call error is skipped. Other checks still apply. A valid response explicitly denying the request blocks it with either setting. [Dynamic admission control](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/)

## Memory walk

![Wax seal · Duck in a sandwich · Two badges · Service bell](pages/postcard.jpg)

Enter the galley. Crack the wax seal on a sandwich, compare the cooks’ badges, then ring the service bell. Follow one order all the way to the sleepy gremlin.

1. Does a verified signature tell you whether the sandwich contains a duck?
2. What does mutual TLS establish? Can either cook order anything?
3. Which signal follows one slow request through several services?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “The sandwich was signed. The duck was a surprise.”

1. It ties a signing key or verified identity to the artifact. Inspect the ingredients, build evidence and vulnerability findings separately.
2. Both peers authenticate and traffic is protected. Authorization still decides what a caller may do.
3. A distributed trace links spans for one request. Metrics show trends. Logs supply recorded events.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. The right chef signed a digest. What additional evidence describes the builder and inputs associated with that artifact?**

- **A** Verified build provenance
- **B** An image tag
- **C** The cluster’s TLS certificate

<details><summary>Check your answer</summary>

**A · Verified build provenance**

Check the provenance for the artifact and verify its source. A valid signature on the image alone leaves the build process unspecified. [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance)

</details>

**2. A Pod uses imagePullSecrets. Where must the referenced registry Secret live?**

- **A** In the registry’s storage volume
- **B** Only in kube-system
- **C** In the Pod’s namespace

<details><summary>Check your answer</summary>

**C · In the Pod’s namespace**

Kubernetes looks up image pull Secrets in the same namespace as the Pod. Give them only the required access. [Container images](https://kubernetes.io/docs/concepts/containers/images/)

</details>

**3. An authenticated mesh client should only read menus. Which additional check decides whether it may place orders?**

- **A** A shorter certificate lifetime
- **B** An authorization policy
- **C** An extra image scan

<details><summary>Check your answer</summary>

**B · An authorization policy**

mTLS identifies the peers and protects the connection. Authorization policy separately controls what the client can request. [Istio security model](https://istio.io/latest/docs/concepts/security/)

</details>

**4. The certificate has a trusted issuer and is within its validity period, but names another service. What should the client do?**

- **A** Accept any service from that issuer
- **B** Ignore the name until rotation
- **C** Reject the identity mismatch

<details><summary>Check your answer</summary>

**C · Reject the identity mismatch**

Trust in the issuer does not establish that the client reached its intended peer. Verify the service identity too. [IETF service identity checks](https://www.rfc-editor.org/rfc/rfc9525.html)

</details>

**5. Which signal best shows where a single instrumented order spent time across three services?**

- **A** A distributed trace
- **B** A daily counter total
- **C** A cluster CPU graph

<details><summary>Check your answer</summary>

**A · A distributed trace**

A trace links spans across operations for that request. Aggregate counters can show scale without identifying the slow hop. [OpenTelemetry signals](https://opentelemetry.io/docs/concepts/signals/)

</details>

**6. Which component may add a missing default field during admission?**

- **A** A validating webhook
- **B** A mutating webhook
- **C** A NetworkPolicy

<details><summary>Check your answer</summary>

**B · A mutating webhook**

Mutating webhooks can return patches. Validating webhooks decide whether the resulting request is acceptable. [Dynamic admission control](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 5.1 · Supply Chain Security | [1](pages/page-01.jpg), [2](pages/page-02.jpg), [3](pages/page-03.jpg), [10](pages/page-10.jpg) | 25 |
| 5.2 · Image Repository | [4](pages/page-04.jpg) | 42 |
| 5.3 · Observability | [7](pages/page-07.jpg), [10](pages/page-10.jpg) | 48 |
| 5.4 · Service Mesh | [5](pages/page-05.jpg), [10](pages/page-10.jpg) | 21 |
| 5.5 · PKI | [5](pages/page-05.jpg), [6](pages/page-06.jpg) | 40 |
| 5.6 · Connectivity | [8](pages/page-08.jpg) | 29 |
| 5.7 · Admission Control | [9](pages/page-09.jpg) | 3, 9 |

[Back to Flight 43](../README.md)
