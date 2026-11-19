// Что ставит `nemo-play install`: файлы, вшитые в бинарь, и вопросы к человеку (nemo_px::install).

use nemo_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "nemo-play",
    version: env!("CARGO_PKG_VERSION"),
    about: ["плеер видео и музыки на libmpv", "video and music player on libmpv", "player de vídeo e música com libmpv"], // i18n-ok
    deps: "wayland, libxkbcommon, libmpv",
    assets: &[Asset { path: "applications/nemo-play.desktop", body: include_str!("../config/nemo-play.desktop") }],
    choices: &[Choice { ask: ["Открывать видео и музыку в nemo-play по умолчанию?", "Open video and music in nemo-play by default?", "Abrir vídeo e música no nemo-play por padrão?"], assets: &[], default_app: true, note: None }], // i18n-ok
};
