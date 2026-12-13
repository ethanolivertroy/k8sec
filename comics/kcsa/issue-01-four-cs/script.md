# Issue 1 · The 4Cs of Cloud Native Security

Read left to right. Sora deploys a web app. By the time the tea cools, a miner alert has interrupted the celebration. What actually ran?

[Page order](issue.json) · [Technical notes and primary sources](fact-check.md) · [Series guide](../README.md)

## 1 · Front cover

Kube-Kat waves a paw. Sora holds a laptop in front of a pastel blue sky. Two strips tease the problem and the four-layer diagram. The 14% badge refers to the first KCSA domain.

## 2 · Oh no! Production got pwned?!

1. Sora, typing happily, announces a first deployment using `myorg/web:latest` and running as root.
2. A miner alert flashes. “Whaaaat?! My cluster got hacked in five minutes?!”
3. RATTLE!! A white cat slides the window open. “Did somebody deploy :latest as root?!” Sora nearly falls out of the chair.
4. DOOOM! Kube-Kat introduces the 4Cs. Sora is asking a question about the incident. The alert alone cannot establish what happened.

## 3 · The case of the moving tag

1. Sora hangs up the phone. “On-call isolated the Pod and saved the evidence.” Kube-Kat asks, “Which image ran?”
2. The approved digest is A. The deployed digest is B. “The digests don’t match!”
3. On the evidence board, the gremlin lifts the `:latest` tag off a smiling box and ties it to a scowling one. The registry log confirms the change.
4. Sora holds up the lab sample. “The lab found the miner in image B!” Kube-Kat peers through a magnifying glass. “A tag can move. A digest pins the content.”

## 4 · The 4Cs

1. Kube-Kat climbs onto a stool. The whiteboard has four nested boxes, from Cloud through Cluster and Container to Code.
2. “Perfect code can’t fix an overpowered cloud role!”
3. Sora bolts a vault door onto the innermost room while the gremlin steps through a hole in the castle wall. “Ooh, admin access!”
4. Kube-Kat proposes checking each layer from the outside in. “Let’s lock ’em down!”

## 5 · Cloud and cluster

1. At the cloud fortress, Kube-Kat points out the firewall, identity permissions, key management and the EC2 instance metadata endpoint.
2. Sora asks whether a Pod could obtain the node’s credentials. The gremlin bounces off a barrier. Access to an unrestricted metadata service could expose them.
3. Two locks link the API server to etcd. “Use TLS in transit. Configure encryption for Secrets at rest.”
4. The cluster checklist calls out role-based access control (RBAC), Pod Security Admission, NetworkPolicy enforcement and audit logs.

## 6 · Two doors, two locks

1. An envelope sails from a house marked DEV to one marked PROD. Sora asks, “I put them in different namespaces. Why can dev still reach prod?!”
2. At the API counter, Kube-Kat declines a request to read Secrets. The caller lacks the required permission.
3. BONK! An envelope hits the fence between two Pods. This time a network policy blocks the traffic.
4. Sora holds an unplugged cable. “So I just write the policy?” Kube-Kat holds up the socket. “Check that the network plugin enforces it!”

## 7 · Container and code

1. Kube-Kat swaps a box marked ROOT for a little non-root cube and recommends a small, scanned image with a verified signature.
2. Sora promises to validate input, patch dependencies and keep credentials out of Git.
3. A moving tag, root user and writable root filesystem give way to an approved digest, non-root user and read-only root filesystem.
4. Sora checks the signature against a trusted key. “For build details, verify provenance too!”

## 8 · Defense in depth in action

1. CLANG! BONK! The gremlin bounces off the outer wall. Each layer has an example control.
2. “If one defense fails, another can limit the damage!”
3. Over tea and dumplings, Kube-Kat announces a pop quiz. “Defense in depth tastes great!”
4. A vault teases the next issue on cluster components, including the API server, etcd and the kubelet.

## 9–11 · Kube-Kat’s security column

- **9. Pop quiz.** Answer [six original cases](quiz.json) before turning the page. The offline reader offers the same choices under **Quiz**.
- **10. Sora’s field notes.** Compare all four layers and trace the indentation of the [illustrative Linux Pod](pod.yaml). Which defaults can a container override?
- **11. Case closed!** Check each choice against the explanation and cited source. The final prompt returns to page 3. The lab confirmed the miner in B. The log and digests explained how Sora got that image.

## 12 · Back cover

Three Kube-Kat doodles and the six-issue roadmap. Only Issue 1 is checked. Percentages describe exam domain weights.
