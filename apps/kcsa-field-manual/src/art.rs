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

fn decode_jpeg(bytes: &[u8]) -> Pixels {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .expect("embedded art JPEG must be valid")
        .to_rgba8();
    let (w, h) = img.dimensions();
    let px = Pixels::new();
    px.set(w, h, img.into_raw());
    px
}

pub fn art() -> &'static ArtCatalog {
    CATALOG.get_or_init(|| ArtCatalog {
        cat_guide: decode_jpeg(include_bytes!("../../../shared/art/kube-cat/cat_guide.jpg")),
        cat_panic: decode_jpeg(include_bytes!("../../../shared/art/kube-cat/cat_panic.jpg")),
        cat_victory: decode_jpeg(include_bytes!("../../../shared/art/kube-cat/cat_victory.jpg")),
        comic_authn_authz: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_authn_authz.jpg"
        )),
        comic_admission: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_admission.jpg"
        )),
        comic_four_cs: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_four_cs.jpg"
        )),
        comic_etcd_secrets: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_etcd_secrets.jpg"
        )),
        comic_network_policy: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_network_policy.jpg"
        )),
        comic_kubelet_control_plane: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_kubelet_control_plane.jpg"
        )),
        comic_supply_chain: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_supply_chain.jpg"
        )),
        comic_runtime_isolation: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_runtime_isolation.jpg"
        )),
        comic_threat_model: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_threat_model.jpg"
        )),
        comic_audit_compliance: decode_jpeg(include_bytes!(
            "../../../shared/art/kube-cat/comic_audit_compliance.jpg"
        )),
    })
}
