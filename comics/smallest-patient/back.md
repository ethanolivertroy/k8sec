## Code Blue exam rules

> Fifty weighted KCSA questions covering all six exam domains and all 43 official competencies.

### Exact CNCF domain weights

This practice test follows the published Linux Foundation and CNCF KCSA domain weights: 7 questions on Cloud Native Security (14%), 11 on Cluster Component Security (22%), 11 on Security Fundamentals (22%), 8 on the Kubernetes Threat Model (16%), 8 on Platform Security (16%), and 5 on Compliance and Security Frameworks (10%).

Set a 90-minute timer to match real exam pacing. Write your answers on paper before looking at the Answer Key so you test recall rather than recognition.

### Using the cell map under time pressure

When a long exam stem looks tangled, place it on the Cell vs. Cluster diagram first. Ask which layer it belongs to: the outer building (Cloud), the chromatin vault (etcd), the nuclear pore (AuthN, AuthZ, Admission), a worker bay (kubelet, CRI, Pod), the plasma membrane (NetworkPolicy), an infection (Threat Model), sterile supply (Supply Chain and Platform), or morning rounds (Compliance).

! Practice drill modeled on the published KCSA curriculum checked on 29 December 2026. Scores help find weak spots and do not predict an exam result.

## Weighted KCSA scorecard

> Score 2 points per right answer (100 points total). Any domain under 75% tells you which chapter to review next.

### Tally by exam domain

    D1  Overview of Cloud Native Security (14%)    Q01-Q07    ___ / 7
    D2  Cluster Component Security        (22%)    Q08-Q18    ___ / 11
    D3  Kubernetes Security Fundamentals  (22%)    Q19-Q29    ___ / 11
    D4  Kubernetes Threat Model           (16%)    Q30-Q37    ___ / 8
    D5  Platform Security                 (16%)    Q38-Q45    ___ / 8
    D6  Compliance & Security Frameworks  (10%)    Q46-Q50    ___ / 5
    ------------------------------------------------------------------
    TOTAL SCORE (Multiply correct count by 2)                 ___ / 100

### Turn missed questions into study notes

For anything you miss, jot down three quick lines in your notebook: the wrong option that pulled you in, the Kubernetes rule that disproves it, and the cell or medic cue that helps you remember it next time.

! Use the Skills Index on the next pages to jump straight from any competency code back to its chapter and field notes.

## The walk back at sunrise

> Close the book and walk Pip backward from morning rounds to the outer walls. If you can explain each stop out loud, you know the material.

### Six stops from memory

Stop 6 (Morning rounds): name all six NIST CSF 2.0 functions starting with Govern. Explain how an SBOM (SPDX or CycloneDX) differs from SLSA build provenance, and why a passing kube-bench run never replaces manual CIS checks.

Stop 5 (Sterile supply): explain why a valid Cosign signature and a clean Trivy scan check different things, why Istio STRICT beats PERMISSIVE, and why failurePolicy: Ignore still honors an explicit Deny from a reachable webhook.

Stop 4 (Code Sepsis): tell normal controller reconciliation apart from malicious persistence (CronJob, DaemonSet, static Pod). Match DoS, RCE, network sniffing, mounted SA tokens, and container breakout to their defenses.

Stop 3 (Nuclear pore and bilayer): trace AuthN, AuthZ, and Admission (and remember which read verbs skip Admission). Recite the three PSS profiles, PSA modes, why base64 is encoding instead of encryption, and why two NetworkPolicies combine like VDAC and ceramide channels.

Stop 2 (Living cluster anatomy): walk from etcd and kube-apiserver out to kube-scheduler, kubelet, CRI, kube-proxy vs. CNI, Pod securityContext, kubeconfig, and CSI storage.

Stop 1 (Four walls): list Cloud, Cluster, Container, and Code, and explain why a green cloud firewall still fails if the image tag moves or app code is vulnerable.

! Assess, diagnose, intervene, reassess. Bring those four habits to every exam question.
