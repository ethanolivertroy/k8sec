#!/usr/bin/env python3
"""
Build the Kube-Kats KCSA Illustrated Learning Guide for Kobo Colour eReaders.

A conceptual, learning-first pocket book designed for the KCSA (Kubernetes and
Cloud Native Security Associate) exam — no YAML diffs and no quiz grilling.
Focuses on mental models, plain-English explanations, attack stories,
comparison tables, 10 Color E-Ink vector SVG diagrams, and all 10 Kube-Kat comics.

Generates:
  - apps/kube-kats/dist/kobo/kube-kats-kcsa-field-manual.epub
  - apps/kube-kats/dist/kobo/kube-kats-kcsa-field-manual.kepub.epub
  - apps/kube-kats/dist/kobo/preview.html
"""
from __future__ import annotations

import html
import re
import zipfile
from datetime import datetime, timezone
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
ART_DIR = REPO_ROOT / "shared" / "art" / "kube-kat"
DIAGRAMS_DIR = REPO_ROOT / "shared" / "art" / "diagrams"
OUT_DIR = REPO_ROOT / "apps" / "kube-kats" / "dist" / "kobo"

BOOK_TITLE = "Kube-Kats Illustrated Guide to KCSA"
BOOK_AUTHOR = "Kube-Kats / k8sec.dev"
BOOK_ID = "urn:uuid:7c4b5d1e-6f28-4c1a-9a3b-8e2d4f1c9b02"

# ---------------------------------------------------------------------------
# Color E-Ink (Kaleido 3) Papercraft Palette
# ---------------------------------------------------------------------------
CSS = """\
@charset "UTF-8";
body {
  font-family: Georgia, "Bookerly", "Noto Serif", serif;
  color: #1e1b18;
  background-color: #ffffff;
  line-height: 1.6;
  margin: 0;
  padding: 0 0.45em;
}
h1, h2, h3 {
  font-family: -apple-system, "Avenir Next", "Helvetica Neue", sans-serif;
  color: #1e1b18;
  page-break-after: avoid;
  break-after: avoid;
}
h1 {
  font-size: 1.55em;
  border-bottom: 2.5px solid #b84a27;
  padding-bottom: 0.25em;
  margin-top: 0.4em;
  margin-bottom: 0.45em;
}
h2 {
  font-size: 1.16em;
  color: #1f6e6c;
  margin-top: 1.3em;
  margin-bottom: 0.35em;
}
h3 {
  font-size: 1.0em;
  color: #8c381c;
  margin-top: 1.0em;
  margin-bottom: 0.25em;
}
p {
  margin: 0.45em 0 0.75em 0;
}
.kicker {
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-size: 0.78em;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #b84a27;
  margin-bottom: 0.2em;
}
.subtitle {
  font-style: italic;
  color: #4a443f;
  margin-top: 0;
  margin-bottom: 0.9em;
}
.badge {
  display: inline-block;
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-size: 0.75em;
  font-weight: 700;
  background-color: #f3e8d8;
  color: #7c4d0f;
  border: 1px solid #c99a45;
  border-radius: 4px;
  padding: 0.12em 0.5em;
  margin-bottom: 0.5em;
}
.figure {
  margin: 1.0em 0;
  padding: 0.55em;
  border: 1.5px solid #d4c8b8;
  border-radius: 6px;
  background-color: #faf7f2;
  text-align: center;
  page-break-inside: avoid;
  break-inside: avoid;
}
.figure img {
  max-width: 100%;
  height: auto;
  display: block;
  margin: 0 auto;
}
.caption {
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-size: 0.82em;
  color: #4a443f;
  margin-top: 0.45em;
  text-align: left;
  line-height: 1.4;
}
.caption strong {
  color: #1e1b18;
}
.callout {
  margin: 0.95em 0;
  padding: 0.65em 0.85em;
  border-left: 4px solid #1f6e6c;
  background-color: #f1f7f6;
  border-radius: 0 5px 5px 0;
  page-break-inside: avoid;
  break-inside: avoid;
}
.callout-story {
  border-left-color: #b84a27;
  background-color: #fdf4f0;
}
.callout-recap {
  border-left-color: #2e6f40;
  background-color: #f0f7f2;
}
.callout-title {
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-weight: 700;
  font-size: 0.9em;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  margin-bottom: 0.35em;
  color: #1e1b18;
}
code {
  font-family: "JetBrains Mono", Menlo, Consolas, monospace;
  font-size: 0.85em;
  background-color: #f3eee6;
  padding: 0.05em 0.25em;
  border-radius: 3px;
}
table {
  width: 100%;
  border-collapse: collapse;
  margin: 0.85em 0;
  font-size: 0.88em;
}
th, td {
  border: 1px solid #c9bfb0;
  padding: 0.4em 0.55em;
  text-align: left;
  vertical-align: top;
}
th {
  background-color: #efe7db;
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-weight: 700;
}
ul, ol {
  padding-left: 1.3em;
  margin: 0.35em 0 0.75em 0;
}
li {
  margin-bottom: 0.35em;
}
.cover-wrap {
  text-align: center;
  padding: 1.2em 0.5em;
}
.cover-title {
  font-size: 1.95em;
  border: none;
  color: #1e1b18;
  margin: 0.3em 0 0.15em 0;
}
.cover-sub {
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-size: 1.02em;
  color: #b84a27;
  font-weight: 700;
  margin-bottom: 0.8em;
}
.cover-img {
  max-width: 62%;
  height: auto;
  margin: 0.8em auto;
  border: 2px solid #1e1b18;
  border-radius: 10px;
}
.cover-meta {
  font-family: -apple-system, "Helvetica Neue", sans-serif;
  font-size: 0.86em;
  color: #4a443f;
  margin-top: 1em;
}
"""


# ---------------------------------------------------------------------------
# Crisp Color E-Ink Vector SVG Diagrams (10 diagrams)
# ---------------------------------------------------------------------------
def svg_wrap(w: int, h: int, body: str) -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" '
        f'width="{w}" height="{h}" role="img">\n'
        f'  <defs>\n'
        f'    <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" '
        f'markerWidth="7" markerHeight="7" orient="auto-start-reverse">\n'
        f'      <path d="M 0 1 L 10 5 L 0 9 z" fill="#1e1b18"/>\n'
        f'    </marker>\n'
        f'    <marker id="arr-red" viewBox="0 0 10 10" refX="9" refY="5" '
        f'markerWidth="7" markerHeight="7" orient="auto-start-reverse">\n'
        f'      <path d="M 0 1 L 10 5 L 0 9 z" fill="#b84a27"/>\n'
        f'    </marker>\n'
        f'  </defs>\n'
        f'  <rect x="0" y="0" width="{w}" height="{h}" rx="8" fill="#ffffff"/>\n'
        f'{body}\n'
        f'</svg>\n'
    )


def box(x, y, w, h, title, sub="", fill="#f6f3ee", stroke="#1e1b18", title_color="#1e1b18"):
    t_y = y + (h / 2 - 4 if sub else h / 2 + 5)
    out = [
        f'  <rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7" fill="{fill}" stroke="{stroke}" stroke-width="2"/>',
        f'  <text x="{x + w/2}" y="{t_y}" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="13.5" font-weight="700" fill="{title_color}">{html.escape(title)}</text>',
    ]
    if sub:
        out.append(
            f'  <text x="{x + w/2}" y="{t_y + 16}" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">{html.escape(sub)}</text>'
        )
    return "\n".join(out)


def arrow(x1, y1, x2, y2, label="", dashed=False, red=False, lx=None, ly=None):
    stroke = "#b84a27" if red else "#1e1b18"
    marker = "url(#arr-red)" if red else "url(#arr)"
    dash = ' stroke-dasharray="6,4"' if dashed else ""
    out = [
        f'  <line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{stroke}" stroke-width="2"{dash} marker-end="{marker}"/>'
    ]
    if label:
        tx = lx if lx is not None else (x1 + x2) / 2
        ty = ly if ly is not None else (y1 + y2) / 2 - 6
        out.append(
            f'  <text x="{tx}" y="{ty}" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="10.5" font-weight="700" fill="{stroke}">{html.escape(label)}</text>'
        )
    return "\n".join(out)


SVGS: dict[str, str] = {
    "diag_four_cs.svg": svg_wrap(
        680,
        340,
        "\n".join([
            '  <rect x="20" y="16" width="640" height="308" rx="12" fill="#f3e8d8" stroke="#b57c1e" stroke-width="2.5"/>',
            '  <text x="38" y="42" font-family="Helvetica, Arial, sans-serif" font-size="14" font-weight="700" fill="#7c4d0f">1. CLOUD / INFRASTRUCTURE  —  VPC, Cloud IAM, KMS, Block IMDS (169.254.169.254)</text>',
            '  <rect x="52" y="58" width="576" height="244" rx="11" fill="#e6f2f1" stroke="#1f6e6c" stroke-width="2.5"/>',
            '  <text x="70" y="84" font-family="Helvetica, Arial, sans-serif" font-size="14" font-weight="700" fill="#154d4b">2. CLUSTER  —  kube-apiserver TLS, etcd Encryption, RBAC, PSA, NetworkPolicy, Audit</text>',
            '  <rect x="84" y="102" width="512" height="178" rx="10" fill="#fdf1ec" stroke="#b84a27" stroke-width="2.5"/>',
            '  <text x="102" y="128" font-family="Helvetica, Arial, sans-serif" font-size="14" font-weight="700" fill="#8c381c">3. CONTAINER  —  Distroless Images, CVE Scan, Cosign @sha256, Non-Root, Seccomp</text>',
            '  <rect x="128" y="148" width="424" height="106" rx="9" fill="#eaf5ee" stroke="#2e6f40" stroke-width="2.5"/>',
            '  <text x="340" y="190" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="15" font-weight="700" fill="#1b4d29">4. CODE (Application Layer)</text>',
            '  <text x="340" y="214" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="12" fill="#2e4a36">TLS Everywhere · Input Validation · SAST/DAST · SBOM/SCA · No Hardcoded Secrets</text>',
            '  <text x="340" y="238" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11" font-style="italic" fill="#4a443f">Outer-layer compromise undermines inner-layer hardening — defend all 4 layers!</text>',
        ]),
    ),
    "diag_api_pipeline.svg": svg_wrap(
        700,
        240,
        "\n".join([
            box(14, 34, 98, 62, "Client", "kubectl / Pod", "#f6f3ee", "#1e1b18"),
            arrow(112, 65, 134, 65, "TLS"),
            box(136, 34, 102, 62, "1. AuthN", "Cert / OIDC / SA", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(238, 65, 260, 65),
            box(262, 34, 102, 62, "2. AuthZ", "Node, RBAC", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(364, 65, 386, 65),
            box(388, 34, 100, 62, "3. Mutating", "Sidecars / Defaults", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(488, 65, 510, 65),
            box(512, 34, 102, 62, "4. Validating", "PSA / CEL / OPA", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(614, 65, 634, 65),
            box(636, 34, 54, 62, "etcd", "KMS", "#eaf5ee", "#2e6f40", "#1b4d29"),
            arrow(187, 96, 187, 152, "401", dashed=True, red=True, lx=168, ly=128),
            arrow(313, 96, 313, 152, "403", dashed=True, red=True, lx=294, ly=128),
            arrow(563, 96, 563, 152, "403", dashed=True, red=True, lx=544, ly=128),
            box(136, 156, 478, 52, "Rejected by kube-apiserver (Recorded in Audit Log)", "Schema validation runs between Mutating (3) and Validating (4)", "#fdf1ec", "#b84a27", "#8c381c"),
        ]),
    ),
    "diag_control_plane.svg": svg_wrap(
        700,
        300,
        "\n".join([
            '  <rect x="16" y="16" width="374" height="268" rx="10" fill="#f3e8d8" stroke="#b57c1e" stroke-width="2"/>',
            '  <text x="32" y="40" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#7c4d0f">CONTROL PLANE TRUST ZONE</text>',
            box(34, 56, 166, 62, "kube-apiserver", ":6443 mTLS · Audit", "#ffffff", "#1f6e6c", "#154d4b"),
            box(224, 56, 150, 62, "etcd", ":2379 mTLS + KMS v2", "#eaf5ee", "#2e6f40", "#1b4d29"),
            arrow(200, 87, 222, 87, "mTLS"),
            box(34, 148, 166, 52, "controller-manager", "127.0.0.1 · profiling=false", "#ffffff", "#4a5568"),
            box(214, 148, 160, 52, "kube-scheduler", "127.0.0.1 · profiling=false", "#ffffff", "#4a5568"),
            arrow(117, 148, 117, 120),
            arrow(294, 148, 165, 120),
            '  <text x="34" y="232" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• Only kube-apiserver talks to etcd</text>',
            '  <text x="34" y="250" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• API server verifies Kubelet serving cert via CA</text>',
            '  <text x="34" y="268" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• Separate CAs: Cluster, etcd, Front-Proxy</text>',
            '  <rect x="430" y="16" width="254" height="268" rx="10" fill="#e6f2f1" stroke="#1f6e6c" stroke-width="2"/>',
            '  <text x="446" y="40" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#154d4b">WORKER NODE TRUST ZONE</text>',
            box(448, 56, 218, 66, "Kubelet (:10250)", "Webhook AuthZ · readOnlyPort=0", "#ffffff", "#b84a27", "#8c381c"),
            box(448, 148, 218, 52, "containerd / CRI-O", "Pods + Seccomp + cgroups", "#ffffff", "#1f6e6c"),
            arrow(557, 122, 557, 146, "CRI"),
            arrow(390, 87, 446, 87, "mTLS + NodeRestriction", lx=418, ly=74),
            '  <text x="448" y="232" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• Anonymous auth disabled</text>',
            '  <text x="448" y="250" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• Automatic cert rotation enabled</text>',
            '  <text x="448" y="268" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">• Read-only port 10255 closed</text>',
        ]),
    ),
    "diag_systemd_kubelet.svg": svg_wrap(
        680,
        290,
        "\n".join([
            box(230, 14, 220, 44, "Linux Kernel", "Boots host OS", "#f6f3ee", "#1e1b18"),
            arrow(340, 58, 340, 84, "PID 1"),
            box(205, 86, 270, 50, "systemd (Service Manager)", "Manages host background services", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(265, 136, 165, 168, "kubelet.service"),
            arrow(415, 136, 515, 168, "supervises"),
            box(40, 170, 250, 50, "kubelet (Host Process)", "Starts & monitors all Pods on node", "#fdf1ec", "#b84a27", "#8c381c"),
            box(390, 170, 250, 50, "containerd (CRI Runtime)", "Runs container processes", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(290, 195, 388, 195, "CRI gRPC"),
            box(40, 236, 250, 42, "/var/lib/kubelet/config.yaml", "AuthN · AuthZ · readOnlyPort · rotateCerts", "#ffffff", "#4a5568"),
            box(390, 236, 250, 42, "Static & App Pods", "kube-apiserver, etcd, workloads", "#eaf5ee", "#2e6f40", "#1b4d29"),
            arrow(165, 220, 165, 234),
            arrow(515, 220, 515, 234),
        ]),
    ),
    "diag_pss_psa.svg": svg_wrap(
        680,
        250,
        "\n".join([
            box(16, 24, 170, 64, "Namespace Labels", "enforce / audit / warn", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(186, 56, 222, 56),
            box(224, 24, 196, 64, "PodSecurity Admission", "Built-in (replaced PSP v1.25)", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(420, 38, 466, 30, "enforce", red=True),
            arrow(420, 56, 466, 56, "audit"),
            arrow(420, 74, 466, 82, "warn"),
            box(468, 12, 196, 28, "Reject Non-Compliant Pod", "", "#fdf1ec", "#b84a27", "#8c381c"),
            box(468, 44, 196, 28, "Log Audit Annotation", "", "#f6f3ee", "#4a5568"),
            box(468, 76, 196, 28, "CLI Warning (Still Allows)", "", "#f6f3ee", "#4a5568"),
            '  <text x="16" y="138" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#1e1b18">CUMULATIVE POD SECURITY STANDARDS (PSS) PROFILES:</text>',
            box(16, 152, 190, 76, "1. Privileged", "Unrestricted (CNI / CSI)", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(206, 190, 236, 190),
            box(238, 152, 200, 76, "2. Baseline", "Blocks privileged, hostPath, hostNet/PID", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(438, 190, 468, 190),
            box(470, 152, 194, 76, "3. Restricted", "Non-Root, Drop ALL, Seccomp", "#eaf5ee", "#2e6f40", "#1b4d29"),
        ]),
    ),
    "diag_rbac.svg": svg_wrap(
        680,
        245,
        "\n".join([
            box(16, 76, 164, 78, "Subjects", "User · Group · ServiceAccount", "#f6f3ee", "#1e1b18"),
            arrow(180, 98, 238, 62),
            arrow(180, 132, 238, 168),
            box(240, 26, 178, 72, "RoleBinding", "Scoped to ONE Namespace", "#e6f2f1", "#1f6e6c", "#154d4b"),
            box(240, 134, 178, 72, "ClusterRoleBinding", "ALL Namespaces + Cluster", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(418, 48, 474, 42),
            arrow(418, 76, 474, 118, "Exam Trick!", red=True, lx=448, ly=112),
            arrow(418, 170, 474, 170),
            box(476, 14, 188, 56, "Role", "Namespace permissions", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(476, 86, 188, 58, "ClusterRole (Scoped!)", "Limited to RB's Namespace", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            box(476, 156, 188, 56, "ClusterRole (Global)", "Cluster-wide + Nodes/PVs", "#fdf1ec", "#b84a27", "#8c381c"),
            '  <text x="340" y="234" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11.5" font-weight="700" fill="#4a443f">RBAC is purely additive (deny-by-default; no explicit deny rules).</text>',
        ]),
    ),
    "diag_network_mesh.svg": svg_wrap(
        700,
        240,
        "\n".join([
            box(12, 40, 96, 60, "External", "TLS 1.3", "#f6f3ee", "#1e1b18"),
            arrow(108, 70, 134, 70),
            box(136, 40, 116, 60, "Ingress / GW", "cert-manager", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(252, 70, 290, 70, "L3/L4"),
            box(292, 40, 118, 60, "Frontend Pod", "SPIFFE ID A", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(410, 70, 464, 70, "STRICT mTLS"),
            box(466, 40, 116, 60, "Backend Pod", "SPIFFE ID B", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(582, 70, 610, 70, "5432"),
            box(612, 40, 76, 60, "DB", "Pod", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(136, 150, 180, 56, "Compromised Pod", "Flat network eliminated", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(316, 178, 610, 102, "BLOCKED (Default Deny NetworkPolicy)", dashed=True, red=True, lx=470, ly=170),
            '  <text x="350" y="226" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11" fill="#4a443f">NetworkPolicy (CNI: Calico/Cilium) = L3/L4 isolation  |  Service Mesh (Istio/Linkerd) = L7 AuthZ + mTLS</text>',
        ]),
    ),
    "diag_threat_model.svg": svg_wrap(
        700,
        245,
        "\n".join([
            box(14, 30, 122, 62, "1. Initial Access", "Vuln App / Kubeconfig", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(136, 61, 158, 61),
            box(160, 30, 116, 62, "2. Execution", "RCE / kubectl exec", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(276, 61, 298, 61),
            box(300, 30, 126, 62, "3. Priv Esc", "privileged / hostPath", "#fdf1ec", "#b84a27", "#8c381c"),
            arrow(426, 61, 448, 61),
            box(450, 30, 116, 62, "4. Lateral Move", "Flat Net / IMDS", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(566, 61, 588, 61),
            box(590, 30, 98, 62, "5. Impact", "Persist / Exfil", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            box(14, 134, 122, 66, "Defend", "Private API · Scan", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(160, 134, 116, 66, "Defend", "Distroless · RO FS", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(300, 134, 126, 66, "Defend", "Restricted PSA", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(450, 134, 116, 66, "Defend", "NetPol · mTLS", "#eaf5ee", "#2e6f40", "#1b4d29"),
            box(590, 134, 98, 66, "Defend", "Audit · Falco", "#eaf5ee", "#2e6f40", "#1b4d29"),
            arrow(75, 134, 75, 94),
            arrow(218, 134, 218, 94),
            arrow(363, 134, 363, 94),
            arrow(508, 134, 508, 94),
            arrow(639, 134, 639, 94),
            '  <text x="350" y="226" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11" font-weight="700" fill="#4a443f">Pair STRIDE (design-time threat categories) with MITRE ATT&amp;CK for Containers (adversary tactics)</text>',
        ]),
    ),
    "diag_supply_chain.svg": svg_wrap(
        700,
        200,
        "\n".join([
            box(14, 36, 98, 64, "1. Source", "Signed Git", "#f6f3ee", "#1e1b18"),
            arrow(112, 68, 132, 68),
            box(134, 36, 112, 64, "2. Build", "Distroless + SBOM", "#e6f2f1", "#1f6e6c", "#154d4b"),
            arrow(246, 68, 266, 68),
            box(268, 36, 102, 64, "3. Scan", "Trivy / Grype", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(370, 68, 390, 68),
            box(392, 36, 108, 64, "4. Sign", "Cosign + SLSA", "#f3e8d8", "#b57c1e", "#7c4d0f"),
            arrow(500, 68, 520, 68),
            box(522, 36, 164, 64, "5. Admission & Run", "Kyverno @sha256 + Falco", "#eaf5ee", "#2e6f40", "#1b4d29"),
            '  <text x="350" y="142" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11.5" fill="#4a443f">SBOM Formats: SPDX (Linux Foundation) &amp; CycloneDX (OWASP)</text>',
            '  <text x="350" y="164" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="11.5" fill="#4a443f">Compliance Automation: kube-bench (CIS) · Kubescape (NSA/CISA) · Falco (eBPF Runtime)</text>',
        ]),
    ),
    "diag_isolation.svg": svg_wrap(
        680,
        230,
        "\n".join([
            '  <rect x="14" y="18" width="204" height="192" rx="9" fill="#fdf1ec" stroke="#b84a27" stroke-width="2"/>',
            '  <text x="116" y="42" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#8c381c">Standard (runc)</text>',
            box(30, 56, 172, 40, "Container App", "Namespaces + cgroups", "#ffffff", "#4a5568"),
            box(30, 108, 172, 36, "Seccomp / AppArmor", "", "#ffffff", "#4a5568"),
            box(30, 156, 172, 40, "Shared Host Kernel", "Fastest · Weakest boundary", "#f3e8d8", "#b84a27", "#8c381c"),
            '  <rect x="238" y="18" width="204" height="192" rx="9" fill="#f3e8d8" stroke="#b57c1e" stroke-width="2"/>',
            '  <text x="340" y="42" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#7c4d0f">gVisor (runsc)</text>',
            box(254, 56, 172, 40, "Container App", "RuntimeClass: gvisor", "#ffffff", "#4a5568"),
            box(254, 108, 172, 38, "User-Space Kernel", "Sentry intercepts syscalls", "#ffffff", "#b57c1e", "#7c4d0f"),
            box(254, 156, 172, 40, "Host Kernel", "Minimal syscall surface", "#ffffff", "#4a5568"),
            '  <rect x="462" y="18" width="204" height="192" rx="9" fill="#eaf5ee" stroke="#2e6f40" stroke-width="2"/>',
            '  <text x="564" y="42" text-anchor="middle" font-family="Helvetica, Arial, sans-serif" font-size="13" font-weight="700" fill="#1b4d29">Kata Containers</text>',
            box(478, 56, 172, 40, "Container App", "RuntimeClass: kata", "#ffffff", "#4a5568"),
            box(478, 108, 172, 38, "Dedicated Guest Kernel", "Per-Pod isolation", "#ffffff", "#2e6f40", "#1b4d29"),
            box(478, 156, 172, 40, "MicroVM / Hypervisor", "Strongest hardware boundary", "#ffffff", "#2e6f40", "#1b4d29"),
        ]),
    ),
}


def figure_html(img_file: str, title: str, caption: str) -> str:
    return (
        '<div class="figure">\n'
        f'  <img src="../images/{img_file}" alt="{html.escape(title)}"/>\n'
        f'  <div class="caption"><strong>{html.escape(title)}:</strong> {html.escape(caption)}</div>\n'
        '</div>\n'
    )


def recap_box(items: list[str]) -> str:
    lis = "\n".join(f"    <li>{item}</li>" for item in items)
    return (
        '<div class="callout callout-recap">\n'
        '  <div class="callout-title">3 Things to Remember</div>\n'
        f'  <ul>\n{lis}\n  </ul>\n'
        '</div>\n'
    )


def story_box(title: str, body: str) -> str:
    return (
        '<div class="callout callout-story">\n'
        f'  <div class="callout-title">What Goes Wrong Without It — {html.escape(title)}</div>\n'
        f'  <p>{body}</p>\n'
        '</div>\n'
    )


def build_chapters() -> list[tuple[str, str, str]]:
    chapters: list[tuple[str, str, str]] = []

    # Cover
    chapters.append((
        "00-cover.xhtml",
        "Cover",
        '<div class="cover-wrap">\n'
        '  <div class="kicker">KUBE-KATS POCKET EDITION · COLOR E-INK</div>\n'
        '  <h1 class="cover-title">Kube-Kats Illustrated Guide to KCSA</h1>\n'
        '  <div class="cover-sub">A Conceptual Field Manual for Learning Kubernetes Security</div>\n'
        '  <img class="cover-img" src="../images/cat_guide.png" alt="Kube-Kat Mascot"/>\n'
        '  <p>8 Plain-English Chapters · 10 Eraser Architecture Diagrams<br/>'
        '10 Kube-Kat Manga Comics · Mental Models &amp; Attack Stories</p>\n'
        '  <div class="cover-meta">No YAML memorization. No quiz grilling. Just how Kubernetes security actually works.<br/>k8sec.dev</div>\n'
        '</div>\n',
    ))

    # Front Matter
    chapters.append((
        "01-blueprint.xhtml",
        "How the KCSA Exam Works",
        '<div class="kicker">START HERE</div>\n'
        '<h1>How to Learn for the KCSA Exam</h1>\n'
        '<p>Unlike the CKA or CKS (which are hands-on terminal exams), the <strong>Kubernetes and Cloud Native Security Associate (KCSA)</strong> '
        'is a <strong>90-minute, 60-question multiple-choice exam</strong> (passing score: <strong>75%</strong>). '
        'You will never have to write a YAML manifest from scratch on the KCSA — instead, the exam tests whether you '
        'understand <em>how Kubernetes security pieces fit together</em>, <em>what each component protects</em>, and <em>which control stops which attack</em>.</p>\n'
        '<p>This pocket book is built for the <strong>learning phase</strong>. Read it straight through on your Kobo to build '
        'solid mental models — then, whenever you feel ready to test recall, hop into the interactive Kube-Kats app.</p>\n'
        '<table>\n'
        '  <thead><tr><th>Official KCSA Domain</th><th>Weight</th><th>Where You Learn It</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td>Overview of Cloud Native Security</td><td><strong>14%</strong></td><td>Chapter 1</td></tr>\n'
        '    <tr><td>Kubernetes Cluster Component Security</td><td><strong>22%</strong></td><td>Chapter 3</td></tr>\n'
        '    <tr><td>Kubernetes Security Fundamentals</td><td><strong>22%</strong></td><td>Chapters 2, 4, 5</td></tr>\n'
        '    <tr><td>Kubernetes Threat Model</td><td><strong>16%</strong></td><td>Chapter 7</td></tr>\n'
        '    <tr><td>Platform Security</td><td><strong>16%</strong></td><td>Chapters 2, 6, 8</td></tr>\n'
        '    <tr><td>Compliance and Security Frameworks</td><td><strong>10%</strong></td><td>Chapter 8</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        '<div class="callout">\n'
        '  <div class="callout-title">Kobo Colour Reading Tip</div>\n'
        '  <p>Double-tap any SVG architecture diagram or Kube-Kat comic on your Kobo to zoom in and pan cleanly at full 300 PPI sharpness.</p>\n'
        '</div>\n',
    ))

    # Chapter 1: 4C's
    chapters.append((
        "02-four-cs.xhtml",
        "1. The 4C's of Cloud Native Security",
        '<div class="kicker">CHAPTER 1 · OVERVIEW OF CLOUD NATIVE SECURITY</div>\n'
        '<span class="badge">14% of KCSA</span>\n'
        '<h1>The 4C\'s of Cloud Native Security</h1>\n'
        '<p class="subtitle">Why security is built like Russian nesting dolls — from the Cloud inward to your Code.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>When people first learn Kubernetes security, they often jump straight to hardening containers or writing cleaner code. '
        'The <strong>4C\'s model</strong> (Cloud, Cluster, Container, Code) exists to remind you that security layers are <strong>concentric</strong>: '
        'every inner layer depends on the safety of the layers around it. If someone breaks into your Cloud account or your Cluster control plane, '
        'it doesn\'t matter how carefully you hardened the app inside the container.</p>\n'
        + figure_html("diag_four_cs.jpg", "The 4C's Concentric Model", "Each layer adds independent controls (defense in depth). Start securing from the outside in.")
        + '<h2>Walking Through Each Layer</h2>\n'
        '<ul>\n'
        '  <li><strong>1. Cloud (or Corporate Data Center):</strong> The outer foundation — physical servers, VPC networks, firewalls, KMS encryption keys, and Cloud IAM. Even on managed Kubernetes (EKS, GKE, AKS), the <em>Shared Responsibility Model</em> applies: the cloud provider secures the hardware and control-plane uptime, while <strong>you</strong> are still responsible for RBAC, Pod hardening, NetworkPolicies, Secrets, and container images.</li>\n'
        '  <li><strong>2. Cluster:</strong> Kubernetes itself — locking down the API server, encrypting <code>etcd</code>, hardening worker Kubelets, enforcing RBAC, Pod Security Admission, NetworkPolicies, and Audit Logging.</li>\n'
        '  <li><strong>3. Container:</strong> The packaged workload — using minimal/distroless base images (no shell, no package manager), scanning images for CVEs, signing images cryptographically, pinning immutable SHA-256 digests, running non-root, and sandboxing untrusted workloads.</li>\n'
        '  <li><strong>4. Code:</strong> Your application — TLS everywhere, input validation, static/dynamic security testing (SAST/DAST), dependency scanning (SCA), and never hardcoding secrets in source code.</li>\n'
        '</ul>\n'
        + figure_html("comic_four_cs.jpg", "Kube-Kat Comic — The 4C's & Blocking IMDS", "Putting a vulnerable app in a container doesn't magically make it secure — and leaving IMDS open lets a Pod jump straight out to the Cloud layer!")
        + story_box(
            "The Cloud Metadata Escape (169.254.169.254)",
            "Imagine a web app Pod has a bug that lets an attacker make outbound HTTP requests (SSRF). On cloud VMs, the special IP <code>169.254.169.254</code> serves the Cloud Instance Metadata Service (IMDS), which hands out temporary IAM credentials attached to the worker node. If you haven't blocked Pod egress to <code>169.254.169.254</code> and enforced IMDSv2 (with hop limit 1) plus per-ServiceAccount Workload Identity, a tiny bug in the Code layer turns into a full Cloud-layer takeover.",
        )
        + recap_box([
            "The 4C's order from outside to inside: <strong>Cloud → Cluster → Container → Code</strong>.",
            "<strong>Shared Responsibility:</strong> Managed Kubernetes (EKS/GKE/AKS) never handles your RBAC, NetworkPolicies, Pod security, or image scanning for you.",
            "Protect the Cloud-to-Cluster boundary with private API endpoints, Workload Identity (IRSA), IMDSv2, and blocking egress to <code>169.254.169.254</code>.",
        ]),
    ))

    # Chapter 2: API Pipeline & Admission Control
    chapters.append((
        "03-api-pipeline.xhtml",
        "2. API Pipeline & Admission Control",
        '<div class="kicker">CHAPTER 2 · FUNDAMENTALS &amp; PLATFORM SECURITY</div>\n'
        '<span class="badge">22% Fundamentals · 16% Platform</span>\n'
        '<h1>Kubernetes API Pipeline &amp; Admission Control</h1>\n'
        '<p class="subtitle">Every single kubectl command and cluster action passes through one front door: kube-apiserver.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>Think of <code>kube-apiserver</code> as airport security for your entire cluster. Nothing gets saved to <code>etcd</code> '
        'without walking through a strict, unskippable sequence of checkpoints. Knowing the exact order of these checkpoints is one of '
        'the highest-leverage concepts on the KCSA exam.</p>\n'
        + figure_html("diag_api_pipeline.jpg", "The 6-Stage API Request Security Pipeline", "Requests clear TLS, AuthN (who are you?), AuthZ (are you allowed?), Mutating Admission, Schema Validation, and Validating Admission before hitting etcd.")
        + '<h2>How Each Checkpoint Works</h2>\n'
        '<ol>\n'
        '  <li><strong>Transport Security (TLS):</strong> All traffic enters over HTTPS on port <code>6443</code>. Plaintext HTTP is never used.</li>\n'
        '  <li><strong>Authentication (AuthN — "Who are you?"):</strong> Verifies identity via X.509 client certificates, OIDC tokens, webhook tokens, or ServiceAccount JWTs. If Kubernetes doesn\'t recognize you, it rejects you with <strong>401 Unauthorized</strong>. Anonymous requests should always be disabled.</li>\n'
        '  <li><strong>Authorization (AuthZ — "Are you allowed?"):</strong> Checks whether that verified identity can perform the requested verb (<code>get</code>, <code>create</code>, <code>delete</code>) on that resource. Production clusters use <strong>Node + RBAC</strong> authorization (never <code>AlwaysAllow</code>). Failures return <strong>403 Forbidden</strong>.</li>\n'
        '  <li><strong>Mutating Admission Controllers:</strong> These run <em>first</em> because they can modify the object on the fly — for example, injecting a Service Mesh sidecar container or forcing <code>imagePullPolicy: Always</code> (via <code>AlwaysPullImages</code>).</li>\n'
        '  <li><strong>Object Schema Validation:</strong> Kubernetes verifies the mutated object is still valid Kubernetes YAML/JSON.</li>\n'
        '  <li><strong>Validating Admission Controllers:</strong> These inspect the <em>final</em> object and either allow it or reject it with <strong>403 Forbidden</strong>. Examples include built-in <code>PodSecurity</code>, <code>NodeRestriction</code>, native <code>ValidatingAdmissionPolicy</code> (which uses CEL expressions right inside the API server), and external policy engines like <strong>OPA Gatekeeper</strong> (Rego) and <strong>Kyverno</strong> (YAML).</li>\n'
        '</ol>\n'
        + figure_html("comic_admission.jpg", "Kube-Kat Comic — Admission Control Gatekeeper", "Validating runs AFTER Mutating so security policies always inspect the final version of the Pod before it reaches etcd.")
        + '<h2>Two Crucial Details: Failure Policies &amp; Audit Logs</h2>\n'
        '<p>When you run an external validating webhook (like an image signature checker), you choose what happens if the webhook crashes or times out: '
        '<code>failurePolicy: Fail</code> rejects requests (<strong>fail-closed</strong>, safer for security), whereas <code>failurePolicy: Ignore</code> '
        'lets them through (<strong>fail-open</strong>, risky if an attacker DoSes your webhook). Always exclude <code>kube-system</code> so a broken webhook can\'t lock you out of fixing the cluster.</p>\n'
        '<p>Meanwhile, <strong>Audit Logging</strong> records every API call as a timeline of who did what and when. Audit levels range from <code>None</code> → <code>Metadata</code> → <code>Request</code> → <code>RequestResponse</code>.</p>\n'
        + story_box(
            "Leaking Every Secret Into Your Log Server",
            "A well-meaning engineer turns on <code>RequestResponse</code> audit logging for all resources to get maximum visibility. Because <code>RequestResponse</code> logs the full HTTP payload, every time any Pod reads a Kubernetes Secret, the plaintext password or API key gets written straight into the audit log files and shipped to your logging dashboard. Always audit <code>Secrets</code> at <strong>Metadata</strong> level only — you see <em>who</em> read the Secret and <em>when</em>, without ever logging its contents.",
        )
        + recap_box([
            "Memorize the order: <strong>TLS → AuthN (401) → AuthZ (403) → Mutating → Schema → Validating (403) → etcd</strong>.",
            "<strong>ValidatingAdmissionPolicy (CEL)</strong> runs natively inside <code>kube-apiserver</code>; <strong>OPA Gatekeeper</strong> and <strong>Kyverno</strong> are the top policy-as-code admission engines.",
            "Log <code>Secrets</code> at <strong>Metadata</strong> audit level only — never <code>Request</code> or <code>RequestResponse</code>.",
        ]),
    ))

    # Chapter 3: Control Plane, etcd & Kubelet
    chapters.append((
        "04-control-plane.xhtml",
        "3. Control Plane, etcd & Kubelet",
        '<div class="kicker">CHAPTER 3 · KUBERNETES CLUSTER COMPONENT SECURITY</div>\n'
        '<span class="badge">22% of KCSA</span>\n'
        '<h1>Control Plane, etcd &amp; Kubelet Hardening</h1>\n'
        '<p class="subtitle">How the brain of the cluster (control plane) and the hands on each machine (Kubelet) stay locked down.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>A Kubernetes cluster splits into two major trust zones: the <strong>Control Plane</strong> (which makes decisions and stores all cluster state) '
        'and the <strong>Worker Nodes</strong> (which actually run your untrusted application containers). Because worker nodes run code exposed to the internet, '
        'you must assume a worker node could be compromised — and design the boundary so a compromised worker cannot take over the control plane or other nodes.</p>\n'
        + figure_html("diag_control_plane.jpg", "Control Plane vs. Worker Node Trust Boundaries", "Every control-plane link uses mutual TLS, only kube-apiserver touches etcd, and NodeRestriction limits each Kubelet to its own Node.")
        + '<h2>The Crown Jewels: etcd</h2>\n'
        '<p><code>etcd</code> is the key-value database holding every object in your cluster — Deployments, RBAC rules, ConfigMaps, and <strong>Secrets</strong>. '
        'Two rules govern <code>etcd</code> security: first, <strong>only <code>kube-apiserver</code></strong> should ever be allowed to talk to it (over mTLS on port <code>2379</code>, with a separate CA); '
        'second, Kubernetes stores Secrets as plain <strong>Base64</strong> by default — and Base64 is encoding, <em>not</em> encryption. To protect Secrets at rest (including in etcd backups), '
        'you must configure an <code>EncryptionConfiguration</code> on <code>kube-apiserver</code>, ideally backed by a cloud or Vault <strong>KMS v2</strong> provider.</p>\n'
        + figure_html("comic_etcd_secrets.jpg", "Kube-Kat Comic — Base64 Is NOT Encryption!", "Anyone who can read etcd or an etcd snapshot can decode Base64 Secrets in one second unless encryption at rest is enabled.")
        + '<h2>Why Kubelet Runs Under systemd (Not as a Static Pod)</h2>\n'
        '<p>Control-plane components like <code>kube-apiserver</code>, <code>etcd</code>, <code>kube-controller-manager</code>, and <code>kube-scheduler</code> '
        'run as <em>static Pods</em> from manifests in <code>/etc/kubernetes/manifests</code>. The <strong>Kubelet</strong> is different: because the Kubelet is '
        'the agent responsible for <em>starting</em> Pods on a node, it cannot run as a Pod itself!</p>\n'
        '<p>Instead, Linux boots <strong><code>systemd</code></strong> (PID 1, the host\'s service manager), and <code>systemd</code> launches <code>kubelet.service</code> '
        'directly on the host OS, pointing it to its live settings file (<code>/var/lib/kubelet/config.yaml</code>). Whenever you harden Kubelet settings, '
        'you tell <code>systemd</code> to reload the service.</p>\n'
        + figure_html("diag_systemd_kubelet.jpg", "How systemd Launches Kubelet on Every Node", "Linux Kernel boots systemd (PID 1), which supervises both kubelet and containerd. Kubelet reads /var/lib/kubelet/config.yaml and launches all Pods.")
        + '<h2>Hardening the Kubelet &amp; Control Plane</h2>\n'
        '<ul>\n'
        '  <li><strong>Disable Anonymous Auth:</strong> Never allow unauthenticated requests to Kubelet port <code>10250</code>.</li>\n'
        '  <li><strong>Use Webhook Authorization (Not AlwaysAllow):</strong> <code>AlwaysAllow</code> lets any caller run commands inside containers on that node. <code>Webhook</code> asks <code>kube-apiserver</code> (via <code>SubjectAccessReview</code>) whether the caller has RBAC permission.</li>\n'
        '  <li><strong>Close Port 10255:</strong> Set <code>readOnlyPort: 0</code>. Port 10255 is an unauthenticated read-only endpoint that leaks Pod specs and node metadata to anyone on the network.</li>\n'
        '  <li><strong>Rotate Certificates Automatically:</strong> Enable <code>rotateCertificates: true</code> (client certs) and <code>serverTLSBootstrap: true</code> (serving certs) so Kubelet renews short-lived TLS certs via CSRs before they expire.</li>\n'
        '  <li><strong>Lock Down Controller Manager &amp; Scheduler:</strong> Bind both to <code>127.0.0.1</code>, disable profiling (<code>--profiling=false</code>), and give each controller its own ServiceAccount credentials.</li>\n'
        '  <li><strong>NodeRestriction Admission Plugin:</strong> Prevents a compromised Kubelet from modifying other nodes or hijacking Pods scheduled elsewhere.</li>\n'
        '</ul>\n'
        + figure_html("comic_kubelet_control_plane.jpg", "Kube-Kat Comic — Locking Down Kubelet & Control Plane", "Close port 10255, disable anonymous auth, switch to Webhook AuthZ, and keep controller-manager & scheduler on localhost.")
        + recap_box([
            "<strong>etcd</strong> holds the entire cluster state — isolate it behind <code>kube-apiserver</code> with mTLS and encrypt Secrets at rest with <strong>KMS v2</strong>.",
            "<strong>Kubelet</strong> runs as a host <code>systemd</code> service (<code>/var/lib/kubelet/config.yaml</code>): disable anonymous auth, use <code>Webhook</code> AuthZ, close port <code>10255</code>, and enable <code>rotateCertificates</code>.",
            "<strong>NodeRestriction</strong> + mTLS keep a compromised worker node from attacking the rest of the cluster.",
        ]),
    ))

    # Chapter 4: Pod Security Standards & Admission
    chapters.append((
        "05-pod-security.xhtml",
        "4. Pod Security Standards & Admission",
        '<div class="kicker">CHAPTER 4 · KUBERNETES SECURITY FUNDAMENTALS</div>\n'
        '<span class="badge">22% of KCSA</span>\n'
        '<h1>Pod Security Standards (PSS) &amp; Admission (PSA)</h1>\n'
        '<p class="subtitle">How Kubernetes stops dangerous containers at the door — using nothing more than Namespace labels.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>By default, Kubernetes lets a Pod ask for dangerous Linux privileges: running as root, sharing the host\'s network or process table, '
        'or mounting the host\'s hard drive. In older versions of Kubernetes, admins fought this with <em>PodSecurityPolicy (PSP)</em>, which was '
        'notoriously confusing and was <strong>deprecated in v1.21 and removed in v1.25</strong>.</p>\n'
        '<p>Its built-in replacement is much cleaner and splits into two simple concepts: <strong>Pod Security Standards (PSS)</strong> define '
        '<em>the rules</em> (3 security levels), and <strong>Pod Security Admission (PSA)</strong> is the built-in admission controller that '
        '<em>enforces those rules per Namespace</em> using simple labels.</p>\n'
        + figure_html("diag_pss_psa.jpg", "PSS Profiles & PSA Enforcement Modes", "Profiles are cumulative (Restricted includes everything in Baseline), and all 3 modes (enforce, audit, warn) can be combined on the same Namespace.")
        + '<h2>The 3 Profiles vs. The 3 Modes</h2>\n'
        '<table>\n'
        '  <thead><tr><th>PSS Profile</th><th>What It Allows / Blocks</th><th>When to Use It</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td><strong>Privileged</strong></td><td>Completely unrestricted.</td><td>Only system namespaces (CNI plugins, storage drivers, monitoring DaemonSets).</td></tr>\n'
        '    <tr><td><strong>Baseline</strong></td><td>Blocks known privilege escalations: no <code>privileged: true</code>, no <code>hostPath</code>, no <code>hostNetwork</code>/<code>hostPID</code>/<code>hostIPC</code>.</td><td>Good minimum floor for general apps without breaking legacy containers.</td></tr>\n'
        '    <tr><td><strong>Restricted</strong></td><td>Full production hardening: must run non-root, drop <code>ALL</code> Linux capabilities, disable privilege escalation, and enable a Seccomp profile (<code>RuntimeDefault</code>).</td><td>Security-critical and multi-tenant production workloads.</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        '<p>Each Namespace can combine three independent <strong>PSA modes</strong> at the same time:</p>\n'
        '<ul>\n'
        '  <li><strong><code>enforce</code>:</strong> Actively rejects any Pod that violates the policy.</li>\n'
        '  <li><strong><code>audit</code>:</strong> Allows the Pod, but stamps an audit annotation in the Kubernetes audit log.</li>\n'
        '  <li><strong><code>warn</code>:</strong> Allows the Pod, but prints a warning straight to the user\'s terminal.</li>\n'
        '</ul>\n'
        '<div class="callout">\n'
        '  <div class="callout-title">Smart Rollout Pattern</div>\n'
        '  <p>You can set <code>enforce: baseline</code> while simultaneously setting <code>warn: restricted</code> and <code>audit: restricted</code>. That way you block dangerous escapes today while safely discovering which teams need to fix their containers before flipping enforcement to <code>restricted</code>!</p>\n'
        '</div>\n'
        + story_box(
            "What Namespaces Alone Do NOT Protect",
            "Many beginners assume putting Team A and Team B in separate Namespaces isolates them securely. It doesn't! Namespaces only provide <em>logical</em> grouping (for names, RBAC, PSA labels, and ResourceQuotas). By default, Pods in different Namespaces still share the same flat network and the same worker node Linux kernel. True multi-tenant <strong>Isolation and Segmentation</strong> layers Namespaces + RBAC + NetworkPolicies + ResourceQuotas + Restricted PSA — and for untrusted tenants, dedicated node pools or sandboxed runtimes (gVisor/Kata).",
        )
        + recap_box([
            "<strong>PSP was removed in v1.25</strong> — built-in <strong>PSS (3 profiles) + PSA (3 modes)</strong> is the modern standard.",
            "Profiles are cumulative: <code>Privileged</code> → <code>Baseline</code> (no hostPath/privileged) → <code>Restricted</code> (non-root, drop ALL caps, seccomp).",
            "Namespaces alone are a <em>soft</em> logical boundary, not a network or kernel security boundary.",
        ]),
    ))

    # Chapter 5: RBAC, ServiceAccounts & Identity
    chapters.append((
        "06-rbac-identity.xhtml",
        "5. RBAC & ServiceAccounts",
        '<div class="kicker">CHAPTER 5 · KUBERNETES SECURITY FUNDAMENTALS</div>\n'
        '<span class="badge">22% of KCSA</span>\n'
        '<h1>RBAC, ServiceAccounts &amp; Least-Privilege Identity</h1>\n'
        '<p class="subtitle">Who can touch what inside your cluster — and the classic RBAC exam trick everyone should know.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>Kubernetes <strong>Role-Based Access Control (RBAC)</strong> is built on three simple building blocks: '
        '<strong>Subjects</strong> (who — a User, Group, or Pod ServiceAccount), <strong>Roles</strong> (what actions are allowed), '
        'and <strong>Bindings</strong> (the glue connecting a Subject to a Role).</p>\n'
        '<p>The golden rule of Kubernetes RBAC is that it is <strong>purely additive</strong>. Everything is denied by default, '
        'and there are <strong>no explicit "deny" rules</strong>. If you want to remove a permission, you remove or narrow the Role granting it.</p>\n'
        + figure_html("diag_rbac.jpg", "RBAC Scoping & The Classic Exam Trick", "The Binding — not the Role — decides the scope when a RoleBinding points to a ClusterRole!")
        + '<h2>The Classic KCSA Exam Trick</h2>\n'
        '<p>Why would you ever pair a <strong><code>RoleBinding</code></strong> (namespace-scoped) with a <strong><code>ClusterRole</code></strong> (cluster-scoped)? '
        'Because platform teams love writing reusable ClusterRoles once (like <code>view</code> or <code>edit</code>) and binding them to different teams in their own namespaces. '
        'When you bind a <code>ClusterRole</code> using a <strong><code>RoleBinding</code></strong>, those permissions apply <strong>ONLY inside that single Namespace</strong> — never cluster-wide! '
        'By contrast, a <code>ClusterRoleBinding</code> grants the permissions across <em>every</em> Namespace plus cluster-wide objects like Nodes and PersistentVolumes.</p>\n'
        + figure_html("comic_authn_authz.jpg", "Kube-Kat Comic — AuthN (401) vs. AuthZ (403) & RBAC", "Never grant wildcards (*) in production, and verify effective permissions with kubectl auth can-i.")
        + '<h2>ServiceAccounts &amp; Hidden Privilege Escalation Verbs</h2>\n'
        '<p>Humans authenticate with Users/Groups (managed externally via OIDC or certs), while <strong>Pods</strong> authenticate with <strong>ServiceAccounts</strong>. '
        'By default, Kubernetes mounts a ServiceAccount bearer token into every Pod at <code>/var/run/secrets/kubernetes.io/serviceaccount/token</code>. '
        'Most web apps never need to talk to the Kubernetes API — so disabling automatic token mounting (<code>automountServiceAccountToken: false</code>) '
        'eliminates a free credential sitting on disk if the container is breached.</p>\n'
        '<p>Also watch out for dangerous RBAC permissions that act as backdoors to cluster-admin: '
        '<code>pods/exec</code> (lets a user run commands inside other Pods and steal their tokens), '
        '<code>secrets</code> read access, and the special RBAC verbs <strong><code>bind</code></strong>, <strong><code>escalate</code></strong>, and <strong><code>impersonate</code></strong> '
        '(which let a user grant themselves higher privileges or act as another identity).</p>\n'
        + recap_box([
            "RBAC is <strong>purely additive</strong> (deny by default, no deny rules). Test permissions with <code>kubectl auth can-i</code>.",
            "<strong>Exam trick:</strong> <code>RoleBinding</code> + <code>ClusterRole</code> = permissions limited to <em>that RoleBinding's namespace only</em>.",
            "Disable <code>automountServiceAccountToken</code> on Pods that don't call the Kubernetes API, and tightly restrict <code>pods/exec</code>, <code>secrets</code>, <code>bind</code>, <code>escalate</code>, and <code>impersonate</code>.",
        ]),
    ))

    # Chapter 6: Network Policies, CNI & Service Mesh
    chapters.append((
        "07-network-mesh.xhtml",
        "6. Network Policies & Service Mesh",
        '<div class="kicker">CHAPTER 6 · PLATFORM SECURITY &amp; FUNDAMENTALS</div>\n'
        '<span class="badge">16% Platform · 22% Fundamentals</span>\n'
        '<h1>Network Policies, CNI &amp; Service Mesh Zero-Trust</h1>\n'
        '<p class="subtitle">Turning a wide-open flat cluster network into encrypted, least-privilege zero-trust traffic.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>Out of the box, Kubernetes networking is <strong>completely flat and unencrypted</strong>. Any Pod in any Namespace can open a TCP connection '
        'to any other Pod in any other Namespace, and traffic travels in plaintext. That makes life easy for developers — and effortless for attackers '
        'who compromise a single public-facing frontend Pod and want to pivot straight to your database.</p>\n'
        + figure_html("diag_network_mesh.jpg", "Zero-Trust Networking: NetworkPolicy + Service Mesh", "Layer L3/L4 NetworkPolicies (enforced by your CNI) with L7 Service Mesh mTLS and cryptographic SPIFFE identities.")
        + '<h2>NetworkPolicy vs. Service Mesh (Know the Difference!)</h2>\n'
        '<table>\n'
        '  <thead><tr><th>Feature</th><th>Kubernetes NetworkPolicy</th><th>Service Mesh (Istio / Linkerd)</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td><strong>OSI Layer</strong></td><td>L3 / L4 (IPs, Pod/Namespace labels, TCP/UDP ports)</td><td>L7 (HTTP methods, URL paths, gRPC, JWT headers)</td></tr>\n'
        '    <tr><td><strong>Encryption</strong></td><td>No (filtering only)</td><td>Yes — automatic mutual TLS (<strong>mTLS</strong>)</td></tr>\n'
        '    <tr><td><strong>Identity</strong></td><td>Pod IPs &amp; labels</td><td>Cryptographic <strong>SPIFFE</strong> X.509 identities (auto-rotated)</td></tr>\n'
        '    <tr><td><strong>Enforced By</strong></td><td>NetworkPolicy-capable <strong>CNI</strong> (Calico, Cilium, Antrea) — <em>NOT kube-proxy!</em></td><td>Sidecar or ambient proxies managed by mesh control plane</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        + figure_html("comic_network_policy.jpg", "Kube-Kat Comic — Default-Deny NetworkPolicy Bouncer", "Start with Default Deny for both Ingress and Egress, then explicitly allow only required connections (and don't forget DNS port 53!).")
        + '<h2>Ingress, Gateway API &amp; STRICT mTLS</h2>\n'
        '<p>At the cluster edge, terminate HTTPS/TLS at your <strong>Ingress</strong> or modern <strong>Gateway API</strong> controller and automate certificate '
        'issuance and renewal with <strong><code>cert-manager</code></strong> (so certs never silently expire at 2 AM). The Gateway API also improves '
        'separation of duties: platform admins control the <code>Gateway</code> and TLS keys, while app teams only manage their own <code>HTTPRoute</code> rules.</p>\n'
        '<p>Inside a Service Mesh, <code>PERMISSIVE</code> mTLS mode is only for gradual migration because it still allows plaintext connections. '
        'Production namespaces should switch to <strong><code>STRICT</code> mTLS</strong> so every service-to-service packet is mutually authenticated and encrypted.</p>\n'
        + recap_box([
            "Kubernetes networking is flat by default; <strong>CNI plugins</strong> (Calico, Cilium, Antrea) enforce NetworkPolicies — <code>kube-proxy</code> does NOT.",
            "<strong>NetworkPolicy</strong> = L3/L4 firewall rules (start with Default Deny Ingress &amp; Egress + allow DNS port 53).",
            "<strong>Service Mesh</strong> = automatic <code>STRICT</code> mTLS + <strong>SPIFFE</strong> workload identities + L7 HTTP/gRPC authorization.",
        ]),
    ))

    # Chapter 7: Kubernetes Threat Model
    chapters.append((
        "08-threat-model.xhtml",
        "7. Kubernetes Threat Model",
        '<div class="kicker">CHAPTER 7 · KUBERNETES THREAT MODEL</div>\n'
        '<span class="badge">16% of KCSA</span>\n'
        '<h1>Kubernetes Threat Model &amp; Attack Surface</h1>\n'
        '<p class="subtitle">Thinking like an attacker so you know exactly which defense breaks each step of the kill chain.</p>\n'
        '<h2>The Big Idea</h2>\n'
        '<p>Security controls make much more sense when you trace an actual attack from start to finish. '
        'In Kubernetes, an intruder rarely starts with <code>cluster-admin</code>. Instead, they chain small misconfigurations together: '
        'get into a container → escape or escalate privileges → move sideways across the network → plant persistence → steal sensitive data or disrupt the cluster.</p>\n'
        + figure_html("diag_threat_model.jpg", "The Kubernetes Attack Kill Chain & Defenses", "Every link in the attacker's chain can be broken by a specific Kubernetes security control.")
        + '<h2>STRIDE Mapped to Kubernetes</h2>\n'
        '<p><strong>STRIDE</strong> is a design-time threat modeling framework that helps you brainstorm 6 categories of risk before deploying. '
        'Pair it with <strong>MITRE ATT&amp;CK for Containers</strong>, which catalogs real-world adversary tactics and techniques used to build detections.</p>\n'
        '<table>\n'
        '  <thead><tr><th>STRIDE Threat</th><th>Kubernetes Attack Example</th><th>Primary Defense</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td><strong>S</strong>poofing</td><td>Stolen ServiceAccount token or forged client cert</td><td>mTLS, OIDC, disable unnecessary SA token automount</td></tr>\n'
        '    <tr><td><strong>T</strong>ampering</td><td>Overwriting mutable <code>:latest</code> image or modifying files in container</td><td>Signed <code>@sha256</code> digests, <code>readOnlyRootFilesystem: true</code></td></tr>\n'
        '    <tr><td><strong>R</strong>epudiation</td><td>Attacker deletes Pods to cover their tracks</td><td>Off-node <code>kube-apiserver</code> Audit Logs</td></tr>\n'
        '    <tr><td><strong>I</strong>nfo Disclosure</td><td>Reading plaintext Base64 Secrets in <code>etcd</code> or audit logs</td><td>KMS v2 <code>EncryptionConfiguration</code>, Audit <code>Metadata</code></td></tr>\n'
        '    <tr><td><strong>D</strong>enial of Service</td><td>Fork bomb, OOM exhaustion, or flooding <code>kube-apiserver</code> / <code>etcd</code></td><td><strong>API Priority &amp; Fairness (APF)</strong>, <code>ResourceQuota</code>, <code>LimitRange</code>, <code>podPidsLimit</code></td></tr>\n'
        '    <tr><td><strong>E</strong>levation of Privilege</td><td>Container escape via <code>privileged: true</code>, <code>hostPID</code>, or <code>docker.sock</code></td><td>Restricted PSA, drop <code>ALL</code> caps, tight RBAC</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        + figure_html("comic_threat_model.jpg", "Kube-Kat Comic — Sealing Container Escapes & STRIDE", "Mounting /var/run/docker.sock or hostPath: / into a Pod is equivalent to handing out root shells on the host node.")
        + '<h2>The 5 Persistence Traps &amp; DoS Defenses to Know</h2>\n'
        '<p>Once an attacker is inside a cluster, how do they make sure they stay in even if you restart Pods? They abuse Kubernetes\'s own self-healing features: '
        'creating a rogue <strong>DaemonSet</strong> (runs on every current and future node), a <strong>CronJob</strong> (re-runs on a schedule), '
        'a <strong>Static Pod</strong> in <code>/etc/kubernetes/manifests</code> (recreated by Kubelet even if deleted via kubectl), '
        'a malicious <strong>MutatingWebhookConfiguration</strong> (silently injects sidecars into new Pods), or a backdoor <strong>ClusterRoleBinding</strong>.</p>\n'
        '<p>And for <strong>Denial of Service</strong>, remember the four distinct shields: <strong>API Priority &amp; Fairness (APF)</strong> protects <code>kube-apiserver</code> from request floods; '
        '<strong>LimitRange</strong> caps individual containers; <strong>ResourceQuota</strong> caps total CPU/RAM/object counts across a Namespace (protecting <code>etcd</code> too!); '
        'and Kubelet\'s <strong><code>podPidsLimit</code></strong> stops fork bombs inside a container from freezing the host node.</p>\n'
        + recap_box([
            "<strong>STRIDE</strong> = design-time threat categories; <strong>MITRE ATT&amp;CK for Containers</strong> = real-world adversary tactics for detection.",
            "Top persistence vectors: <strong>DaemonSet</strong>, <strong>CronJob</strong>, <strong>Static Pods</strong>, <strong>MutatingWebhook</strong>, and backdoor <strong>ClusterRoleBindings</strong>.",
            "Top DoS shields: <strong>APF</strong> (API server), <strong>ResourceQuota + LimitRange</strong> (Namespace/etcd), and <strong><code>podPidsLimit</code></strong> (fork bombs).",
        ]),
    ))

    # Chapter 8: Supply Chain, Runtime Isolation & Compliance
    chapters.append((
        "09-supply-chain-compliance.xhtml",
        "8. Supply Chain, Isolation & Compliance",
        '<div class="kicker">CHAPTER 8 · COMPLIANCE, SUPPLY CHAIN &amp; ISOLATION</div>\n'
        '<span class="badge">10% Compliance · 16% Platform</span>\n'
        '<h1>Supply Chain, Runtime Isolation &amp; Compliance</h1>\n'
        '<p class="subtitle">Trusting what you build, sandboxing what you run, and proving compliance automatically.</p>\n'
        '<h2>1. Securing the Software Supply Chain</h2>\n'
        '<p>Even a perfectly configured Kubernetes cluster will be compromised if you deploy a backdoored or vulnerable container image. '
        'Supply chain security verifies every step from source code to running Pod:</p>\n'
        + figure_html("diag_supply_chain.jpg", "End-to-End Software Supply Chain Pipeline", "Build minimal distroless images, generate SBOMs, scan for CVEs, sign with Cosign + SLSA provenance, and verify at admission.")
        + '<ul>\n'
        '  <li><strong>Minimal / Distroless Images:</strong> Strip out shells (<code>/bin/sh</code>), package managers, and tools like <code>curl</code> — fewer CVEs and nothing for an attacker to use after RCE.</li>\n'
        '  <li><strong>SBOM (Software Bill of Materials):</strong> A machine-readable ingredient list of every library inside your image — know the two standard formats: <strong>SPDX</strong> (Linux Foundation) and <strong>CycloneDX</strong> (OWASP).</li>\n'
        '  <li><strong>SLSA &amp; Cosign:</strong> <strong>SLSA</strong> provenance proves <em>how and where</em> an artifact was built (stopping build tampering); <strong>Cosign (Sigstore)</strong> cryptographically signs images so admission controllers (Kyverno/OPA) reject unsigned images.</li>\n'
        '  <li><strong>Image Repositories:</strong> Pin immutable <code>@sha256</code> digests instead of mutable <code>:latest</code> tags, enforce private registry RBAC &amp; tag immutability (e.g., CNCF Harbor), scan with <strong>Trivy/Grype</strong>, and allowlist only approved registries.</li>\n'
        '</ul>\n'
        + figure_html("comic_supply_chain.jpg", "Kube-Kat Comic — Supply Chain Hardening", "Friends don't let friends deploy bloated, unsigned :latest images to production.")
        + '<h2>2. Runtime Isolation: Shared Kernel vs. Sandboxes</h2>\n'
        '<p>Standard containers (<code>runc</code>) are <em>not</em> virtual machines — they are regular Linux processes isolated by '
        '<strong>Namespaces</strong> (what a process can see), <strong>cgroups</strong> (how much CPU/RAM/PIDs it can use), '
        '<strong>Seccomp</strong> (which syscalls it can make), and <strong>AppArmor/SELinux</strong> (Mandatory Access Control). '
        'Because they still share the host Linux kernel, a kernel bug can allow container escape.</p>\n'
        '<p>For untrusted or multi-tenant workloads, Kubernetes lets you assign a sandboxed <strong><code>RuntimeClass</code></strong>: '
        '<strong>gVisor</strong> intercepts syscalls in a user-space kernel (Sentry), while <strong>Kata Containers</strong> wraps each Pod inside a lightweight microVM with its own dedicated guest kernel.</p>\n'
        + figure_html("diag_isolation.jpg", "Container Isolation Spectrum", "Choose your isolation boundary based on trust level: runc (shared kernel) → gVisor (user-space kernel) → Kata Containers (microVM).")
        + figure_html("comic_runtime_isolation.jpg", "Kube-Kat Comic — Shared Kernel vs. Sandboxed Runtimes", "Namespaces isolate visibility; cgroups cap resources; Seccomp, gVisor, and Kata protect the host kernel.")
        + '<h2>3. Compliance Frameworks &amp; Runtime Detection</h2>\n'
        '<p>KCSA loves asking which framework or tool fits which job — keep these four crisp in your head:</p>\n'
        '<table>\n'
        '  <thead><tr><th>Framework / Tool</th><th>What It Focuses On</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td><strong>CIS Kubernetes Benchmark</strong> + <code>kube-bench</code></td><td>Prescriptive configuration checklist for control plane, etcd, and worker nodes.</td></tr>\n'
        '    <tr><td><strong>NSA / CISA Hardening Guide</strong> + <code>Kubescape</code></td><td>Practical Kubernetes hardening guidance (Pod security, network separation, AuthN/AuthZ, auditing).</td></tr>\n'
        '    <tr><td><strong>NIST SP 800-190</strong></td><td>Risk-based Application Container Security Guide across images, registries, orchestrators, containers, and host OS.</td></tr>\n'
        '    <tr><td><strong>Falco</strong> (CNCF Graduated)</td><td>Real-time runtime threat detection using Linux <strong>eBPF</strong> syscalls (catches unexpected <code>/bin/sh</code> spawns or <code>/etc/shadow</code> reads live).</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        + figure_html("comic_audit_compliance.jpg", "Kube-Kat Comic — Falco Runtime Detection & CIS kube-bench", "Static checks (kube-bench) verify configuration before trouble starts; Falco watches live syscalls via eBPF to catch intrusions in real time.")
        + recap_box([
            "<strong>SBOM</strong> = SPDX or CycloneDX ingredient list; <strong>SLSA</strong> = verifiable build provenance; <strong>Cosign</strong> = cryptographic image signing.",
            "<strong>runc</strong> shares the host kernel; <strong>gVisor</strong> adds a user-space kernel; <strong>Kata</strong> runs a microVM with a dedicated kernel (selected via <code>RuntimeClass</code>).",
            "<code>kube-bench</code> = CIS Benchmark; <code>Kubescape</code> = NSA/CISA; <strong>NIST SP 800-190</strong> = full container stack; <strong>Falco</strong> = live eBPF runtime detection.",
        ]),
    ))

    # Back Matter: Night-Before Mental Model Reference
    chapters.append((
        "10-quick-reference.xhtml",
        "One-Page Mental Model Summary",
        '<div class="kicker">QUICK REFERENCE</div>\n'
        '<h1>One-Page KCSA Mental Model Summary</h1>\n'
        '<h2>Critical Ports to Recognize</h2>\n'
        '<table>\n'
        '  <thead><tr><th>Port</th><th>Component</th><th>What to Remember</th></tr></thead>\n'
        '  <tbody>\n'
        '    <tr><td><code>6443</code></td><td>kube-apiserver</td><td>The single front door (HTTPS mTLS); keep private when possible.</td></tr>\n'
        '    <tr><td><code>2379 / 2380</code></td><td>etcd (client / peer)</td><td>mTLS required; ONLY <code>kube-apiserver</code> talks to 2379.</td></tr>\n'
        '    <tr><td><code>10250</code></td><td>Kubelet API</td><td>Disable anonymous auth + require <code>Webhook</code> AuthZ.</td></tr>\n'
        '    <tr><td><code>10255</code></td><td>Kubelet Read-Only</td><td><strong>Always disable</strong> (<code>readOnlyPort: 0</code>) — unauthenticated leak!</td></tr>\n'
        '    <tr><td><code>10257 / 10259</code></td><td>controller-mgr / scheduler</td><td>Bind to <code>127.0.0.1</code> only and disable profiling.</td></tr>\n'
        '  </tbody>\n'
        '</table>\n'
        '<h2>Fast "Which Tool / Concept?" Map</h2>\n'
        '<ul>\n'
        '  <li><strong>Encrypt Secrets at rest in etcd?</strong> → <code>EncryptionConfiguration</code> (KMS v2).</li>\n'
        '  <li><strong>Stop privileged Pods / hostPath natively?</strong> → Pod Security Standards + Pod Security Admission.</li>\n'
        '  <li><strong>Custom admission policies without external webhooks?</strong> → <code>ValidatingAdmissionPolicy</code> (CEL).</li>\n'
        '  <li><strong>Block Pod-to-Pod L3/L4 traffic?</strong> → <code>NetworkPolicy</code> (requires Calico/Cilium/Antrea CNI).</li>\n'
        '  <li><strong>Encrypt Pod-to-Pod traffic + L7 HTTP rules?</strong> → Service Mesh (Istio/Linkerd) with <code>STRICT</code> mTLS &amp; SPIFFE.</li>\n'
        '  <li><strong>Protect API server from request floods?</strong> → API Priority and Fairness (APF).</li>\n'
        '  <li><strong>Isolate untrusted workloads beyond shared kernel?</strong> → <code>RuntimeClass</code> with gVisor or Kata Containers.</li>\n'
        '  <li><strong>Detect live container intrusions via eBPF?</strong> → Falco.</li>\n'
        '</ul>\n'
        + figure_html("cat_victory.jpg", "Ready for Practice?", "Once these mental models feel natural, jump back into Kube-Kats (kats.k8sec.dev) to test yourself with the 367 interactive drills!")
    ))

    return chapters


def wrap_xhtml(title: str, body: str, kepub: bool = False) -> str:
    if kepub:
        counter = [0]

        def add_span(m: re.Match) -> str:
            counter[0] += 1
            tag, attrs, inner = m.group(1), m.group(2) or "", m.group(3)
            return f'<{tag}{attrs}><span class="koboSpan" id="kobo.{counter[0]}.1">{inner}</span></{tag}>'

        body = re.sub(r"<(p|li)(\s[^>]*)?>(.*?)</\1>", add_span, body, flags=re.DOTALL)

    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<!DOCTYPE html>\n'
        '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en" lang="en">\n'
        '<head>\n'
        '  <meta charset="UTF-8"/>\n'
        f'  <title>{html.escape(title)}</title>\n'
        '  <link rel="stylesheet" type="text/css" href="../styles/book.css"/>\n'
        '</head>\n'
        '<body>\n'
        f'{body}\n'
        '</body>\n'
        '</html>\n'
    )


def write_epub(out_path: Path, chapters: list[tuple[str, str, str]], images: dict[str, bytes], kepub: bool = False) -> None:
    now_iso = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    manifest_items = [
        '    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>',
        '    <item id="css" href="styles/book.css" media-type="text/css"/>',
    ]
    spine_items = []
    nav_links = []

    for idx, (fname, title, _) in enumerate(chapters):
        item_id = f"ch{idx:02d}"
        manifest_items.append(
            f'    <item id="{item_id}" href="text/{fname}" media-type="application/xhtml+xml"/>'
        )
        spine_items.append(f'    <itemref idref="{item_id}"/>')
        nav_links.append(f'      <li><a href="text/{fname}">{html.escape(title)}</a></li>')

    for img_name in sorted(images.keys()):
        ext = Path(img_name).suffix.lower()
        if ext == ".svg":
            mt = "image/svg+xml"
        elif ext == ".png":
            mt = "image/png"
        else:
            mt = "image/jpeg"
        img_id = "img_" + re.sub(r"[^a-zA-Z0-9_]", "_", img_name)
        props = ' properties="cover-image"' if img_name == "cat_guide.png" else ""
        manifest_items.append(
            f'    <item id="{img_id}" href="images/{img_name}" media-type="{mt}"{props}/>'
        )

    content_opf = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="pub-id">\n'
        '  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">\n'
        f'    <dc:identifier id="pub-id">{BOOK_ID}</dc:identifier>\n'
        f'    <dc:title>{html.escape(BOOK_TITLE)}</dc:title>\n'
        f'    <dc:creator>{html.escape(BOOK_AUTHOR)}</dc:creator>\n'
        '    <dc:language>en</dc:language>\n'
        '    <dc:description>A conceptual, learning-first illustrated guide to Kubernetes security (KCSA) with 10 Color E-Ink SVG diagrams, all 10 Kube-Kat comics, and clear mental models.</dc:description>\n'
        f'    <meta property="dcterms:modified">{now_iso}</meta>\n'
        '    <meta name="cover" content="img_cat_guide_png"/>\n'
        '  </metadata>\n'
        '  <manifest>\n'
        + "\n".join(manifest_items)
        + '\n  </manifest>\n'
        '  <spine>\n'
        + "\n".join(spine_items)
        + '\n  </spine>\n'
        '</package>\n'
    )

    nav_xhtml = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<!DOCTYPE html>\n'
        '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en" lang="en">\n'
        '<head><meta charset="UTF-8"/><title>Table of Contents</title>'
        '<link rel="stylesheet" type="text/css" href="styles/book.css"/></head>\n'
        '<body>\n'
        '  <nav epub:type="toc" id="toc">\n'
        '    <h1>Table of Contents</h1>\n'
        '    <ol>\n'
        + "\n".join(nav_links)
        + '\n    </ol>\n'
        '  </nav>\n'
        '</body>\n'
        '</html>\n'
    )

    container_xml = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">\n'
        '  <rootfiles>\n'
        '    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>\n'
        '  </rootfiles>\n'
        '</container>\n'
    )

    with zipfile.ZipFile(out_path, "w") as zf:
        zf.writestr("mimetype", "application/epub+zip", compress_type=zipfile.ZIP_STORED)
        zf.writestr("META-INF/container.xml", container_xml, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/content.opf", content_opf, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/nav.xhtml", nav_xhtml, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/styles/book.css", CSS, compress_type=zipfile.ZIP_DEFLATED)
        for fname, title, body in chapters:
            zf.writestr(
                f"OEBPS/text/{fname}",
                wrap_xhtml(title, body, kepub=kepub),
                compress_type=zipfile.ZIP_DEFLATED,
            )
        for img_name, data in images.items():
            zf.writestr(f"OEBPS/images/{img_name}", data, compress_type=zipfile.ZIP_DEFLATED)


def write_preview_html(out_dir: Path, chapters: list[tuple[str, str, str]], images: dict[str, bytes]) -> Path:
    img_dir = out_dir / "images"
    img_dir.mkdir(parents=True, exist_ok=True)
    for name, data in images.items():
        (img_dir / name).write_bytes(data)

    toc_links = "\n".join(
        f'<a href="#{fname}">{html.escape(title)}</a>'
        for fname, title, _ in chapters
    )
    sections = []
    for fname, _, body in chapters:
        fixed = body.replace("../images/", "images/")
        sections.append(f'<section id="{fname}" class="kobo-page">\n{fixed}\n</section>')

    preview = f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1"/>
  <title>{html.escape(BOOK_TITLE)} — Kobo Preview</title>
  <style>
    {CSS}
    html {{ background: #e8e2d8; }}
    body {{ max-width: 720px; margin: 0 auto; padding: 16px; background: #e8e2d8; }}
    .preview-bar {{
      position: sticky; top: 0; z-index: 10;
      background: #1e1b18; color: #faf7f2;
      padding: 10px 14px; border-radius: 8px; margin-bottom: 16px;
      font-family: -apple-system, sans-serif; font-size: 13px;
      display: flex; flex-wrap: wrap; gap: 8px; align-items: center;
    }}
    .preview-bar a {{ color: #f3d098; text-decoration: none; font-size: 12px; }}
    .preview-bar a:hover {{ text-decoration: underline; }}
    .kobo-page {{
      background: #ffffff;
      border: 1px solid #c9bfb0;
      border-radius: 10px;
      padding: 26px 28px;
      margin-bottom: 24px;
      box-shadow: 0 2px 10px rgba(30,27,24,0.08);
    }}
  </style>
</head>
<body>
  <div class="preview-bar">
    <strong>Kobo Colour Preview</strong>
    {toc_links}
  </div>
  {"".join(sections)}
</body>
</html>
"""
    preview_path = out_dir / "preview.html"
    preview_path.write_text(preview, encoding="utf-8")
    return preview_path


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    chapters = build_chapters()

    images: dict[str, bytes] = {}
    diagram_files = sorted(DIAGRAMS_DIR.glob("diag_*.jpg"))
    for diag_path in diagram_files:
        images[diag_path.name] = diag_path.read_bytes()

    needed_art = [
        "cat_guide.png",
        "cat_victory.jpg",
        "comic_four_cs.jpg",
        "comic_admission.jpg",
        "comic_kubelet_control_plane.jpg",
        "comic_etcd_secrets.jpg",
        "comic_authn_authz.jpg",
        "comic_network_policy.jpg",
        "comic_threat_model.jpg",
        "comic_supply_chain.jpg",
        "comic_runtime_isolation.jpg",
        "comic_audit_compliance.jpg",
    ]
    for art_name in needed_art:
        images[art_name] = (ART_DIR / art_name).read_bytes()

    epub_path = OUT_DIR / "kube-kats-kcsa-field-manual.epub"
    kepub_path = OUT_DIR / "kube-kats-kcsa-field-manual.kepub.epub"

    write_epub(epub_path, chapters, images, kepub=False)
    write_epub(kepub_path, chapters, images, kepub=True)
    preview_path = write_preview_html(OUT_DIR, chapters, images)

    print(f"Built EPUB:    {epub_path} ({epub_path.stat().st_size / 1024:.1f} KB)")
    print(f"Built KEPUB:   {kepub_path} ({kepub_path.stat().st_size / 1024:.1f} KB)")
    print(f"Built Preview: {preview_path}")
    print(f"Chapters: {len(chapters)} | Eraser Diagrams: {len(diagram_files)} | Comics & Art: {len(needed_art)}")


if __name__ == "__main__":
    main()
