use crate::memes::ArtKey;
use rune::Pixels;
use std::sync::OnceLock;

pub struct ArtCatalog {
    pub cat_guide: Pixels,
    pub cat_panic: Pixels,
    pub cat_victory: Pixels,
    pub comic_authn_authz: Pixels,
    pub comic_admission: Pixels,
    pub comic_four_cs: Pixels,
    pub comic_etcd_secrets: Pixels,
    pub comic_network_policy: Pixels,
    pub comic_kubelet_control_plane: Pixels,
    pub comic_supply_chain: Pixels,
    pub comic_runtime_isolation: Pixels,
    pub comic_threat_model: Pixels,
    pub comic_audit_compliance: Pixels,
}

impl ArtCatalog {
    pub fn get(&self, key: ArtKey) -> &Pixels {
        match key {
            ArtKey::CatGuide => &self.cat_guide,
            ArtKey::CatPanic => &self.cat_panic,
            ArtKey::CatVictory => &self.cat_victory,
            ArtKey::ComicAuthnAuthz => &self.comic_authn_authz,
            ArtKey::ComicAdmission => &self.comic_admission,
            ArtKey::ComicFourCs => &self.comic_four_cs,
            ArtKey::ComicEtcdSecrets => &self.comic_etcd_secrets,
            ArtKey::ComicNetworkPolicy => &self.comic_network_policy,
            ArtKey::ComicKubeletControlPlane => &self.comic_kubelet_control_plane,
            ArtKey::ComicSupplyChain => &self.comic_supply_chain,
            ArtKey::ComicRuntimeIsolation => &self.comic_runtime_isolation,
            ArtKey::ComicThreatModel => &self.comic_threat_model,
            ArtKey::ComicAuditCompliance => &self.comic_audit_compliance,
        }
    }
}

static CATALOG: OnceLock<ArtCatalog> = OnceLock::new();

fn decode_png(bytes: &[u8]) -> Pixels {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("embedded art PNG must be valid")
        .to_rgba8();
    let (w, h) = img.dimensions();
    let px = Pixels::new();
    px.set(w, h, img.into_raw());
    px
}

pub fn art() -> &'static ArtCatalog {
    CATALOG.get_or_init(|| ArtCatalog {
        cat_guide: decode_png(include_bytes!("../../../shared/art/kube-cat/cat_guide.png")),
        cat_panic: decode_png(include_bytes!("../../../shared/art/kube-cat/cat_panic.png")),
        cat_victory: decode_png(include_bytes!("../../../shared/art/kube-cat/cat_victory.png")),
        comic_authn_authz: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_authn_authz.png"
        )),
        comic_admission: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_admission.png"
        )),
        comic_four_cs: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_four_cs.png"
        )),
        comic_etcd_secrets: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_etcd_secrets.png"
        )),
        comic_network_policy: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_network_policy.png"
        )),
        comic_kubelet_control_plane: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_kubelet_control_plane.png"
        )),
        comic_supply_chain: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_supply_chain.png"
        )),
        comic_runtime_isolation: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_runtime_isolation.png"
        )),
        comic_threat_model: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_threat_model.png"
        )),
        comic_audit_compliance: decode_png(include_bytes!(
            "../../../shared/art/kube-cat/comic_audit_compliance.png"
        )),
    })
}
