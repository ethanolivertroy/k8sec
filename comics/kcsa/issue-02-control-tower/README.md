# 2 · Tower, We Have a Pod!

**Control tower** · Kubernetes Cluster Component Security · 22% of KCSA

[Flight 43](../README.md) · [Field notes](#field-notes) · [Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)

A dumpling has a ticket and no seat. Follow its paperwork from the API desk to a worker node before it misses lunch.

![Kube-Kat directs runaway seats from a headset tower. Sora looks through binoculars. Who seated the snack?](pages/page-01.jpg)

![Bao booked a window seat. A gremlin offers a free upgrade on a memory stick. Kube-Kat bats it away. Untrusted kubeconfig files can execute code. Sora checks her file, cluster and user. “Right window?”](pages/page-02.jpg)

![The API server is the front desk. TLS protects the trip. The etcd vault holds cluster state. Restrict access, protect backups and configure encryption for Secrets. Bao’s lock is made of jelly.](pages/page-03.jpg)

![The controller robot wants three Pods and sees two. It requests another Pod. The scheduler chooses a suitable node. Bao admires the view. Assigned does not mean running.](pages/page-04.jpg)

![The kubelet cart watches for assigned Pods and calls the runtime engine through CRI. The runtime starts the containers. Bao soars on a cloud of steam. “I’m already steamed!”](pages/page-05.jpg)

![Two container roommates share the Pod’s network namespace. The same address and TCP port can clash. They can talk over localhost. They can also snore in stereo.](pages/page-06.jpg)

![The network crew connects Pods, often via CNI. Kube-proxy can program Service routing and some networks replace it. Does the shuttle also enforce NetworkPolicy? “I just drive the bus!”](pages/page-07.jpg)

![Bao’s ice cream in emptyDir survives a container restart but disappears when the Pod leaves its node. A persistent volume can outlive a Pod. Bao presents a PVC. “I claim this freezer.”](pages/page-08.jpg)

![A gremlin in fake ears calls the kubelet on a banana. Restrict access to the API, authenticate callers and check permissions. A monkey eats the phone. “My phone is at one percent.”](pages/page-09.jpg)

![Close your eyes and recall the desk, vault, clipboard, seat map, cart and engine. Name all six jobs. Bao finally has a window seat, but it’s outside the window.](pages/page-10.jpg)

## Field notes

### Inside the tower

**2.1 · Phone desk · API server**

The API server exposes the Kubernetes API. Restrict its network exposure. Use TLS to protect traffic and verify the server. Check identity, authorize the requested action and apply admission checks to eligible requests. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/) · [API request stages](https://kubernetes.io/docs/concepts/security/controlling-access/)

**2.8 · Vault · etcd**

The API server stores cluster state here. Direct access bypasses API authorization. Isolate the datastore, authenticate peers and clients with mutual TLS, protect snapshots and configure encryption for sensitive API data. [Operating etcd](https://kubernetes.io/docs/tasks/administer-cluster/configure-upgrade-etcd/) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/) · [Encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)

**2.2 · Clipboard · controller manager**

It runs control loops to reconcile desired and observed state. A ReplicaSet controller requests a Pod when a replica is missing. Use separate service account credentials per controller and grant only the rights each needs. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Controllers](https://kubernetes.io/docs/concepts/architecture/controller/) · [Deployments](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/) · [RBAC good practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) · [ReplicaSets](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/) · [Controller manager options](https://kubernetes.io/docs/reference/command-line-tools-reference/kube-controller-manager/) · [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/)

### From seat to engine

**2.3 · Seat map · scheduler**

It filters feasible nodes, scores candidates and records a binding through the API. Resource requests and placement constraints matter. Restrict access to its serving endpoint. The scheduler does not start containers. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Pod scheduling](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/) · [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) · [Scheduler options](https://kubernetes.io/docs/reference/command-line-tools-reference/kube-scheduler/) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/)

**2.4 · Blue cart · kubelet**

This node agent works to keep assigned Pods running. Restrict its HTTPS API. Disable anonymous access where possible, authenticate clients and use webhook authorization to check their permissions. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Kubelet authentication and authorization](https://kubernetes.io/docs/reference/access-authn-authz/kubelet-authn-authz/)

**2.5 · Engine · runtime**

The kubelet calls a runtime such as containerd through the Container Runtime Interface (CRI). Protect runtime sockets and apply patches. A RuntimeClass can select a sandboxed runtime for stronger isolation at extra cost. [Container Runtime Interface](https://kubernetes.io/docs/concepts/containers/cri/) · [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/) · [Kubernetes security checklist](https://kubernetes.io/docs/concepts/security/security-checklist/) · [RuntimeClass](https://kubernetes.io/docs/concepts/containers/runtime-class/)

### Cabin and connections

**2.7 · One cabin · Pod**

A Pod is the smallest deployable unit. Its containers share networking, including localhost and ports. They can share mounted volumes. They do not automatically share one writable root filesystem. [Pods](https://kubernetes.io/docs/concepts/workloads/pods/) · [Kubernetes networking](https://kubernetes.io/docs/concepts/services-networking/) · [Volumes and emptyDir](https://kubernetes.io/docs/concepts/storage/volumes/)

**2.9 · Road crew · networking**

A network implementation provides Pod connectivity, often via Container Network Interface (CNI) plugins. Confirm it supports the policies you use. Creating a NetworkPolicy without enforcement changes no traffic. [Kubernetes networking](https://kubernetes.io/docs/concepts/services-networking/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)

**2.6 · Shuttle · kube-proxy**

Kube-proxy can program node rules for Service traffic. Some networks replace it. A working Service is no proof of NetworkPolicy enforcement. Keep kubectl proxy local. It can forward requests to the API with your credentials. [Kubernetes components](https://kubernetes.io/docs/concepts/overview/components/) · [Kubernetes networking](https://kubernetes.io/docs/concepts/services-networking/) · [Service proxy implementations](https://kubernetes.io/docs/reference/networking/virtual-ips/) · [Network policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/) · [Proxies in Kubernetes](https://kubernetes.io/docs/concepts/cluster-administration/proxies/) · [kubectl proxy reference](https://kubernetes.io/docs/reference/kubectl/generated/kubectl_proxy/)

### Tickets and lockers

**2.10 · Check the ticket · client**

A kubeconfig context selects a cluster, a user and an optional namespace. A file can invoke credential helpers. Only use trusted files, protect credentials and verify the target context and server certificate. [Kubeconfig trust and contexts](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/) · [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/)

**2.11 · Locker · storage**

Container Storage Interface (CSI) drivers integrate storage. An emptyDir survives container restarts in a Pod and is removed when it leaves its node. A PersistentVolume (PV) has its own lifecycle. A PersistentVolumeClaim (PVC) requests storage. [Volumes and emptyDir](https://kubernetes.io/docs/concepts/storage/volumes/) · [Persistent volumes](https://kubernetes.io/docs/concepts/storage/persistent-volumes/)

**2.11 · The spare key**

Retain leaves storage for manual recovery after a claim is released. With supported plugins, Delete can remove the storage asset. Protect backups separately. A mounted hostPath can expose sensitive node files. [Persistent volumes](https://kubernetes.io/docs/concepts/storage/persistent-volumes/) · [Volumes and emptyDir](https://kubernetes.io/docs/concepts/storage/volumes/)

### Three crossed wires

**2.4 · Which way is the call going?**

Kubelet calling the API? The Node authorizer scopes kubelet access. NodeRestriction admission limits which Nodes and Pods it may change. Calling the kubelet? Its webhook authorization can ask the API server for a decision. [Node authorization](https://kubernetes.io/docs/reference/access-authn-authz/node/) · [Kubelet authentication and authorization](https://kubernetes.io/docs/reference/access-authn-authz/kubelet-authn-authz/) · [Admission controllers](https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/)

**2.2 · Two controllers, two jobs**

A ReplicaSet controller maintains the Pod count. In a supported cloud setup, the cloud controller manager’s Service controller can call the provider to set up a load balancer for a Service. Different desks, different permissions. [Cloud controller manager](https://kubernetes.io/docs/concepts/architecture/cloud-controller/) · [ReplicaSets](https://kubernetes.io/docs/concepts/workloads/controllers/replicaset/) · [Controller manager options](https://kubernetes.io/docs/reference/command-line-tools-reference/kube-controller-manager/)

**2.5 · Which interface?**

The kubelet uses CRI to ask the runtime to start a container. Think CNI for networking and CSI for storage. Kubernetes removed the built-in Docker Engine adapter, dockershim, in 1.24. A runtime such as containerd speaks CRI. [Container Runtime Interface](https://kubernetes.io/docs/concepts/containers/cri/) · [Container runtimes](https://kubernetes.io/docs/setup/production-environment/container-runtimes/) · [Kubernetes networking](https://kubernetes.io/docs/concepts/services-networking/) · [CSI volumes](https://kubernetes.io/docs/concepts/storage/volumes/#csi)

### Case file · The last seat

A Linux node has 300m CPU left after requests. Does this container fit, considering CPU alone?

*Excerpts for comparison.*

**Seat reservation**

```yaml
resources:
  requests:
    cpu: 250m
  limits:
    cpu: 500m
```

Yes. The scheduler accounts for 250m, a quarter of a CPU. The 500m limit can cap use at runtime. [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) · [Pod scheduling](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/)

**One edit later**

```yaml
resources:
  requests:
    cpu: 400m
  limits:
    cpu: 500m
```

Now the 400m request exceeds the 300m left. This node cannot fit the Pod, even if its usage graph looks quiet. [Resource requests and limits](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) · [Pod scheduling](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/)

## Memory walk

![Phone desk · Vault · Clipboard · Seat map · Blue cart · Orange engine](pages/postcard.jpg)

Answer the ringing phone. Slam the vault. Tap the counting clipboard. Carry the seat map down to the blue cart. Hear the orange engine roar. Say each job out loud.

1. Which two tower objects receive API requests and hold state?
2. Who requests a missing replica and who assigns its node?
3. Who calls the runtime through CRI? Who starts the container?

<details><summary>Open your eyes</summary>

Bao’s boarding pass · “I booked a seat. Nobody said it had to be inside.”

1. The API server is the front desk. The etcd vault stores cluster state.
2. A controller such as the ReplicaSet controller requests a Pod. The scheduler selects a node.
3. The node’s kubelet calls the runtime through CRI. The runtime starts the containers.

</details>

## Quiz

Choose one answer per case. Explain your choice before opening the answer.

**1. A new Pod has no node assignment. Which component normally chooses a node that can meet its requests?**

- **A** The node’s kubelet
- **B** The scheduler
- **C** The container runtime

<details><summary>Check your answer</summary>

**B · The scheduler**

The seat map belongs to the scheduler. It selects a node and records the assignment. The kubelet and runtime handle the next part on that node. [Pod scheduling](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/)

</details>

**2. A healthy ReplicaSet wants three Pods and sees two. Who usually requests a replacement?**

- **A** The ReplicaSet controller
- **B** The scheduler
- **C** The Service proxy

<details><summary>Check your answer</summary>

**A · The ReplicaSet controller**

The counting clipboard represents reconciliation. The controller requests a Pod through the API. Scheduling comes after the Pod exists. [Controllers](https://kubernetes.io/docs/concepts/architecture/controller/)

</details>

**3. API permissions are tight, yet many services can read the entire etcd keyspace directly. Which change addresses that gap?**

- **A** Review only Kubernetes RoleBindings
- **B** Require TLS for the public API alone
- **C** Restrict and authenticate etcd clients

<details><summary>Check your answer</summary>

**C · Restrict and authenticate etcd clients**

A direct datastore read skips the Kubernetes API. Isolate etcd and require authenticated, trusted clients. RBAC on API requests alone cannot close this gap. [Securing a cluster](https://kubernetes.io/docs/tasks/administer-cluster/securing-a-cluster/)

</details>

**4. Bao’s Pod has a node. Which interface does its kubelet use to ask the runtime to start a container?**

- **A** CNI
- **B** CSI
- **C** CRI

<details><summary>Check your answer</summary>

**C · CRI**

CRI connects kubelet and runtime. CNI is for networking. CSI is for storage. Picture the blue cart calling the orange engine. [Container Runtime Interface](https://kubernetes.io/docs/concepts/containers/cri/)

</details>

**5. A container crashes and restarts in the same Pod on the same node. What happens to files in the Pod’s emptyDir?**

- **A** They disappear on any container exit
- **B** They remain available to the restarted container
- **C** They turn into a persistent volume

<details><summary>Check your answer</summary>

**B · They remain available to the restarted container**

The locker belongs to the Pod. A container crash alone leaves the data in place. Removing that Pod from the node removes its emptyDir. [Volumes and emptyDir](https://kubernetes.io/docs/concepts/storage/volumes/)

</details>

**6. A stranger offers a kubeconfig file for a training cluster. What is the safest choice?**

- **A** Get a trusted configuration from the operator
- **B** Use it if its namespace is set to demo
- **C** Run one harmless read first

<details><summary>Check your answer</summary>

**A · Get a trusted configuration from the operator**

The client may invoke a credential program before sending a request. Even a read can involve that setup. A friendly context name proves nothing about the file’s origin. [Kubeconfig trust and contexts](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/)

</details>

## Coverage

Numbers match the field notes and the complete book’s [return flight](../return-flight.md).

| Topic | Story pages | Mixed cases |
|---|---|---|
| 2.1 · API Server | [1](pages/page-01.jpg), [3](pages/page-03.jpg), [10](pages/page-10.jpg) | 13 |
| 2.2 · Controller Manager | [4](pages/page-04.jpg), [10](pages/page-10.jpg) | 2 |
| 2.3 · Scheduler | [4](pages/page-04.jpg), [10](pages/page-10.jpg) | 30 |
| 2.4 · Kubelet | [5](pages/page-05.jpg), [9](pages/page-09.jpg), [10](pages/page-10.jpg) | 50 |
| 2.5 · Container Runtime | [5](pages/page-05.jpg), [10](pages/page-10.jpg) | 10 |
| 2.6 · KubeProxy | [7](pages/page-07.jpg) | 18 |
| 2.7 · Pod | [6](pages/page-06.jpg) | 4 |
| 2.8 · Etcd | [3](pages/page-03.jpg), [10](pages/page-10.jpg) | 34 |
| 2.9 · Container Networking | [7](pages/page-07.jpg) | 7 |
| 2.10 · Client Security | [2](pages/page-02.jpg) | 36 |
| 2.11 · Storage | [8](pages/page-08.jpg) | 20 |

[Back to Flight 43](../README.md)
