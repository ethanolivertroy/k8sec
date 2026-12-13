# Learn KCSA Security: The Manga Way

Sora’s first production deployment sets off a miner alert. Kube-Kat wants to know which image actually ran. Follow the evidence, then try the six cases before turning to the answers.

**[Read Issue 1 on GitHub](issue-01-four-cs/README.md)** · [Build the offline editions](../README.md) · [Check the sources](issue-01-four-cs/fact-check.md)

## Series plan

Each issue takes its theme from a domain in the [Linux Foundation KCSA curriculum](https://training.linuxfoundation.org/certification/kubernetes-and-cloud-native-security-associate-kcsa/). Percentages are exam weights. The series is an independent study aid. Only Issue 1 is available.

| Issue | Story | KCSA domain | Weight | Status |
|---|---|---|---:|---|
| 1 | [The 4Cs of Cloud Native Security](issue-01-four-cs/README.md) | Overview of Cloud Native Security | 14% | 12 pages |
| 2 | Lock Down the Control Plane! | Kubernetes Cluster Component Security | 22% | Planned |
| 3 | The API Server Gauntlet | Kubernetes Security Fundamentals | 22% | Planned |
| 4 | Think Like an Attacker | Kubernetes Threat Model | 16% | Planned |
| 5 | Zero-Trust Mesh & Supply Chain Defense | Platform Security | 16% | Planned |
| 6 | CIS Benchmarks, Audits & Frameworks | Compliance and Security Frameworks | 10% | Planned |

## Where to study the first domain

| Topic | Pages | Practice |
|---|---|---|
| The 4Cs | 4, 8, 10 | Explain why fixing Sora’s application leaves an overpowered cloud role in place. |
| Cloud and infrastructure | 5, 10 | Case 2 on workload identity and case 3 on encryption |
| Controls and frameworks | 5, 10 | Case 5 on admission and a check against the CIS Benchmark |
| Isolation | 6 | Case 4 on ingress and egress |
| Registries and images | 2–3, 7 | Case 1 on protecting release tags |
| Workload and application code | 7, 10 | Case 6 on SQL parameter binding and a Linux Pod example |

## Making the issue

Use the [script](issue-01-four-cs/script.md), [style guide](STYLE_GUIDE.md) and [character sheet](art/character-sheet.png) for continuity. The [manifest](issue-01-four-cs/issue.json) sets reading order. Kube-Kat started as the [Field Manual mascot](../../shared/art/kube-kat/cat_guide.png).
