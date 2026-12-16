(function () {
  const dict = {
    en: {
      nav_features: "Features",
      nav_install: "Install App",
      nav_integrations: "KDE & GNOME Extensions",
      nav_compare: "Comparison",
      hero_eyebrow: "Native Rust · Wayland & X11 · PipeWire",
      hero_title: "Share, record live, or stream any region of your screen",
      hero_lead:
        "Built for ultrawide (21:9, 32:9) and multi-monitor Linux desktops: 100% pure-pixel mirror window, detached floating Mini-HUD, crash-safe live recording, PipeWire virtual webcam, and native KDE Plasma 6 & GNOME Shell panel applets.",
      hero_cta_install: "Install Region to Share",
      hero_cta_extensions: "KDE & GNOME Panel Setup",
      hero_cta_github: "GitHub Releases",

      feat_tag: "What's inside v3.0",
      feat_title: "Designed for clean calls & frictionless recording",
      feat_sub: "Zero overlaid buttons inside your shared stream, zero repeated Wayland permission prompts.",
      f1_title: "Pure Mirror + Detached Mini-HUD",
      f1_desc: "Share a crisp borderless window in Meet, Teams, Discord, Zoom or OBS while keeping controls in a separate floating pill or your desktop top bar.",
      f2_title: "Wayland Portal v6 & KDE Direct Mode",
      f2_desc: "Persists XDG ScreenCast restore_token across restarts and supports KWin stream_region direct region streaming on KDE Plasma 6.",
      f3_title: "Crash-Safe Live Recording",
      f3_desc: "Stream directly to MKV, Fragmented MP4, WebM, GIF, or RTMP/SRT with automatic VA-API / NVENC / CPU hardware encoding and desktop/mic audio.",
      f4_title: "PipeWire Virtual Camera",
      f4_desc: "Expose your selected region as a native PipeWire Video/Source webcam (with optional v4l2loopback bridge for zero-flag Chrome/Meet).",
      f5_title: "Branded Pause / BRB Screen",
      f5_desc: "Freeze and hide your desktop feed on the fly with a custom message card or looping video without closing your Wayland Portal session.",
      f6_title: "KDE Plasma 6 & GNOME Shell Applets",
      f6_desc: "Control live sessions, toggle recording, pause, or trigger saved region presets in 1 click over session D-Bus.",

      cmp_tag: "Choose the right package",
      cmp_title: "Package Format Comparison",
      cmp_sub: "Region to Share is distributed as a Native Binary, a Flatpak, and a Snap. Depending on sandboxing rules, desktop panel extensions behave differently:",
      cmp_col_feature: "Capability",
      cmp_col_native: "Native Binary (by distro)",
      cmp_col_flatpak: "Flatpak (Flathub soon · Releases)",
      cmp_col_snap: "Snap (Strict core24)",
      cmp_r1: "Wayland ScreenCast Portal & X11 XShm capture",
      cmp_r2: "Detached Floating Mini-HUD & Branded Pause Screen",
      cmp_r3: "Live Recording (MKV / fMP4 / WebM / GIF / RTMP) + VA-API",
      cmp_r4: "PipeWire Virtual Camera",
      cmp_r4_native: "Full (+ host v4l2loopback bridge)",
      cmp_r4_sandbox: "PipeWire Video/Source",
      cmp_r5: "KDE Plasma 6 Plasmoid & GNOME Shell Extension",
      cmp_r5_native: "1-click install directly from the app",
      cmp_r5_flatpak: "Supported (install extension on host + D-Bus bridge)",
      cmp_r5_snap: "Not supported (strict AppArmor blocks session D-Bus name)",

      ins_tag: "Step 1 — Application",
      ins_title: "Install Region to Share",
      ins_sub: "Pick the installation method that best fits your Linux distribution and workflow.",
      ins_tab_native: "Native Binary (By Distribution)",
      ins_tab_flatpak: "Flatpak (Flathub Soon · Releases)",
      ins_tab_snap: "Snap Store",

      ins_fp_badge: "Coming Soon on Flathub · Manual Bundle in GitHub Releases",
      ins_fp_title: "Install via Flatpak (Coming soon on Flathub)",
      ins_fp_desc: "Flathub publication is coming soon. Today, you can install the single-file .flatpak bundle manually from GitHub Releases on any distribution (Fedora, Ubuntu, Debian 12, Arch, Silverblue, Kinoite, Bazzite, SteamOS):",
      ins_fp_note_title: "Using KDE Plasma 6 or GNOME Shell panel extensions with Flatpak?",
      ins_fp_note_body: "Because Flatpak isolates ~/.local/share, the panel applet itself must be installed on the host. See the Flatpak Extension Setup section right below.",

      ins_nat_badge: "Zero Sandbox · 1-Click Panel Extensions",
      ins_nat_title: "Native Installation — Choose Your Distribution",
      ins_nat_desc: "The native strategy depends on your distribution's glibc version, codec packaging, and filesystem layout (mutable vs immutable OSTree):",

      distro_tab_older: "Ubuntu 22.04 / Debian 12 / Immutable",
      distro_fed_title: "Fedora Workstation & KDE Plasma (40–44+) — Precompiled Release Binary",
      distro_fed_desc: "Fedora 40+ ships glibc ≥ 2.39 and PipeWire 1.x, so the precompiled GitHub Release binary runs natively. Install runtime dependencies first:",
      distro_fed_rpmfusion: "Tip (AMD/Intel H.264 & HEVC VA-API): stock Fedora ships AV1/VP9 VA-API; if RPM Fusion is enabled, swap ffmpeg-free for ffmpeg --allowerasing and install mesa-va-drivers-freeworld to unlock hardware h264_vaapi.",
      distro_ubu_title: "Ubuntu 24.04+ / Linux Mint 22+ / Pop!_OS 24.04 / Debian 13+ (Trixie)",
      distro_ubu_desc: "Matches the exact Ubuntu 24.04 (glibc 2.39) CI build environment — install runtime libraries via apt and unpack the release tarball:",
      distro_arch_title: "Arch Linux / CachyOS / EndeavourOS / Manjaro",
      distro_arch_desc: "On rolling-release Arch systems, install PipeWire, FFmpeg, and your GPU's VA-API driver (libva-mesa-driver for AMD, intel-media-driver for Intel), then unpack the release tarball:",
      distro_suse_title: "openSUSE Tumbleweed & Leap",
      distro_suse_desc: "On openSUSE Tumbleweed (glibc ≥ 2.39), use the precompiled binary directly after installing runtime packages via zypper (on openSUSE Leap 15.x with older glibc, use the Flatpak bundle or build from source):",
      distro_old_title: "Different Strategy — Ubuntu 22.04 / Debian 12 (Older glibc) & Immutable Distros",
      distro_old_why_title: "Why doesn't the precompiled tarball work everywhere?",
      distro_old_why_body: "The GitHub Release binary is compiled against Ubuntu 24.04 (glibc 2.39). On Ubuntu 22.04 (glibc 2.35) or Debian 12 Bookworm (glibc 2.36), running it directly fails with GLIBC_2.38/2.39 not found. On immutable OSTree desktops (Fedora Silverblue / Kinoite / Bazzite / SteamOS), /usr is read-only.",
      distro_old_opt1: "Strategy A (Silverblue / Kinoite / Bazzite / SteamOS / Any LTS) — Install the self-contained Flatpak bundle from Releases (ships its own Freedesktop 25.08 runtime, independent of host glibc).",
      distro_old_opt2: "Strategy B (Ubuntu 22.04 / Debian 12 native binary) — Compile from source against your system's glibc using rustup:",

      ins_snap_badge: "Ubuntu & snapd Distros · Strict Confinement",
      ins_snap_title: "Install from the Snap Store",
      ins_snap_desc: "Bundles FFmpeg, Mesa/Intel VA-API drivers, and PipeWire client modules inside a strictly confined core24 image.",
      ins_snap_warn_title: "Important — KDE & GNOME Panel Extensions Limitation",
      ins_snap_warn_body: "Strict Snap confinement blocks owning the io.github.solarpush.RegionToShare D-Bus service on the host session bus. The QuickHub GUI and detached floating Mini-HUD work out of the box, but if you want the KDE Plasma 6 or GNOME Shell panel applet, install the Native Binary or Flatpak instead.",

      ext_tag: "Step 2 — Desktop Panel Applets",
      ext_title: "KDE Plasma 6 Plasmoid & GNOME Shell Extension",
      ext_sub: "Select how you installed Region to Share to follow the exact setup flow for your environment:",
      ext_tab_native: "From Native Binary",
      ext_tab_flatpak: "From Flatpak",
      ext_tab_snap: "From Snap (Limitation)",

      ext_nat_title: "1-Click Setup from the Native Binary",
      ext_nat_desc: "When running the native binary, Region to Share has direct access to your user session (~/.local/share, kpackagetool6, gnome-extensions, and systemd --user). You can either click Install inside the app (Settings → KDE & GNOME) or run:",
      ext_nat_kde_h: "KDE Plasma 6 Plasmoid",
      ext_nat_kde_hint: "Then right-click your KDE panel → Add or Manage Widgets → add 'Region to Share'.",
      ext_nat_gnome_h: "GNOME Shell Extension (46–50+)",
      ext_nat_gnome_hint: "On GNOME Wayland, log out/in once if GNOME Shell hasn't loaded the newly copied extension yet, then enable it in the Extensions app.",

      ext_fp_callout_title: "Why didn't the Flatpak app install the extension directly?",
      ext_fp_callout_body: "Inside a Flatpak sandbox, ~/.local/share maps to ~/.var/app/io.github.solarpush.RegionToShare/data and host tools like kpackagetool6 or gnome-extensions are isolated. Installing the applet on your host takes two quick steps:",
      ext_fp_s1_title: "1. Install the KDE Plasmoid or GNOME Extension on your host",
      ext_fp_s1_kde: "On KDE Plasma 6 — download org.kde.plasma.regiontoshare-<version>.plasmoid from GitHub Releases (or KDE Store / Discover):",
      ext_fp_s1_gnome: "On GNOME Shell — download region-to-share@solarpush.github.io-<version>.shell-extension.zip from GitHub Releases (or extensions.gnome.org):",
      ext_fp_s2_title: "2. Register the host D-Bus auto-activation bridge to Flatpak",
      ext_fp_s2_desc: "Flatpak automatically permits io.github.solarpush.RegionToShare to own its D-Bus name while running. Creating this session D-Bus service file lets clicking the KDE/GNOME panel icon wake up the Flatpak automatically even when the app is closed:",

      ext_snap_callout_title: "Why KDE & GNOME panel extensions cannot control the Snap package",
      ext_snap_callout_body: "Both the KDE Plasma 6 Plasmoid and the GNOME Shell Extension communicate with Region to Share over the host session D-Bus name io.github.solarpush.RegionToShare. Under Snap strict confinement:",
      ext_snap_l1: "AppArmor blocks the confined Snap process from claiming io.github.solarpush.RegionToShare on the host session bus (declaring a custom D-Bus slot triggers a manual store review block on Snapcraft).",
      ext_snap_l2: "Strict confinement also blocks writing to host ~/.local/share/plasma/plasmoids, ~/.local/share/gnome-shell/extensions, and ~/.local/share/dbus-1/services.",
      ext_snap_works_title: "What works 100% inside the Snap edition?",
      ext_snap_works_body: "Everything built into the app works normally: QuickHub GUI, the detached floating Mini-HUD pill (which gives you Pause, Live Record, Stop, and Region controls on screen), Wayland ScreenCast Portal, PipeWire Virtual Camera, and FFmpeg live recording.",
      ext_snap_switch_title: "Want the KDE Plasma or GNOME top-bar integration? Switch from Snap to Flatpak (manual bundle from Releases) or Native:",

      copy_label: "Copy",
      copied_label: "Copied!",
      footer_note: "MIT License · Built with Rust for Linux (Wayland & X11)."
    },

    fr: {
      nav_features: "Fonctionnalités",
      nav_install: "Installer l'app",
      nav_integrations: "Extensions KDE & GNOME",
      nav_compare: "Comparatif",
      hero_eyebrow: "Rust Natif · Wayland & X11 · PipeWire",
      hero_title: "Partagez, enregistrez en direct ou streamez n'importe quelle zone de l'écran",
      hero_lead:
        "Conçu pour les écrans ultrawide (21:9, 32:9) et multi-moniteurs sous Linux : fenêtre miroir 100 % pure-pixel, Mini-HUD flottant détaché, enregistrement live crash-safe, webcam virtuelle PipeWire et extensions natives KDE Plasma 6 & GNOME Shell.",
      hero_cta_install: "Installer Region to Share",
      hero_cta_extensions: "Extensions KDE & GNOME",
      hero_cta_github: "GitHub Releases",

      feat_tag: "Nouveautés v3.0",
      feat_title: "Pensé pour des partages propres et un enregistrement instantané",
      feat_sub: "Aucun bouton incrusté dans votre flux vidéo partagé, aucune redemande de permission Wayland à chaque lancement.",
      f1_title: "Miroir Pur + Mini-HUD Détaché",
      f1_desc: "Partagez une fenêtre sans bordure dans Meet, Teams, Discord, Zoom ou OBS tout en gardant vos contrôles dans une pilule flottante séparée ou dans votre barre système.",
      f2_title: "Portail Wayland v6 & Mode Direct KDE",
      f2_desc: "Mémorise le restore_token XDG ScreenCast entre les sessions et supporte le flux direct stream_region de KWin sous KDE Plasma 6.",
      f3_title: "Enregistrement Live Crash-Safe",
      f3_desc: "Écriture continue en MKV, MP4 fragmenté, WebM, GIF ou RTMP/SRT avec accélération matérielle auto VA-API / NVENC / CPU et audio bureau/micro.",
      f4_title: "Caméra Virtuelle PipeWire",
      f4_desc: "Publiez la région choisie comme webcam native PipeWire Video/Source (avec pont v4l2loopback optionnel pour Chrome/Meet).",
      f5_title: "Écran de Pause / BRB Personnalisé",
      f5_desc: "Masquez instantanément votre écran avec un message personnalisé ou une vidéo en boucle sans couper la session Wayland Portal.",
      f6_title: "Applets KDE Plasma 6 & GNOME Shell",
      f6_desc: "Pilotez la session live, l'enregistrement, la pause ou vos presets sauvegardés en 1 clic via D-Bus.",

      cmp_tag: "Choisir le bon format",
      cmp_title: "Comparatif des formats d'installation",
      cmp_sub: "Region to Share est distribué en Binaire Natif, Flatpak et Snap. Selon l'isolation du conteneur, la gestion des extensions de bureau diffère :",
      cmp_col_feature: "Fonctionnalité",
      cmp_col_native: "Binaire Natif (par distribution)",
      cmp_col_flatpak: "Flatpak (Flathub bientôt · Releases)",
      cmp_col_snap: "Snap (Strict core24)",
      cmp_r1: "Capture Portail Wayland ScreenCast & X11 XShm",
      cmp_r2: "Mini-HUD flottant détaché & Écran de pause BRB",
      cmp_r3: "Enregistrement Live (MKV / fMP4 / WebM / GIF / RTMP) + VA-API",
      cmp_r4: "Caméra virtuelle PipeWire",
      cmp_r4_native: "Complet (+ pont hôte v4l2loopback)",
      cmp_r4_sandbox: "PipeWire Video/Source",
      cmp_r5: "Plasmoïde KDE Plasma 6 & Extension GNOME Shell",
      cmp_r5_native: "Installation 1-clic directement depuis l'app",
      cmp_r5_flatpak: "Supporté (installer l'extension sur l'hôte + pont D-Bus)",
      cmp_r5_snap: "Non supporté (AppArmor strict bloque le nom D-Bus de session)",

      ins_tag: "Étape 1 — Application",
      ins_title: "Installer Region to Share",
      ins_sub: "Choisissez la méthode adaptée à votre distribution Linux et à votre usage.",
      ins_tab_native: "Binaire Natif (Par distribution)",
      ins_tab_flatpak: "Flatpak (Bientôt sur Flathub · Releases)",
      ins_tab_snap: "Snap Store",

      ins_fp_badge: "Coming Soon on Flathub · Bundle manuel dans les GitHub Releases",
      ins_fp_title: "Installer via Flatpak (Bientôt sur Flathub)",
      ins_fp_desc: "La publication sur Flathub arrive bientôt. En attendant, vous pouvez installer manuellement le fichier .flatpak directement depuis les GitHub Releases sur n'importe quelle distribution (Fedora, Ubuntu, Debian 12, Arch, Silverblue, Kinoite, Bazzite, SteamOS) :",
      ins_fp_note_title: "Vous utilisez KDE Plasma 6 ou GNOME Shell avec Flatpak ?",
      ins_fp_note_body: "Comme Flatpak isole ~/.local/share, l'applet de barre système doit être installée côté hôte. Suivez la section Extensions KDE & GNOME → Depuis Flatpak juste en dessous.",

      ins_nat_badge: "Zéro Sandbox · Extensions 1-Clic",
      ins_nat_title: "Installation Native — Choisissez votre distribution",
      ins_nat_desc: "La stratégie native dépend de la version de glibc de votre distribution, de ses paquets multimédias et de son système de fichiers (classique ou immuable OSTree) :",

      distro_tab_older: "Ubuntu 22.04 / Debian 12 / Immuables",
      distro_fed_title: "Fedora Workstation & KDE Plasma (40–44+) — Binaire précompilé des Releases",
      distro_fed_desc: "Fedora 40+ embarque glibc ≥ 2.39 et PipeWire 1.x : le binaire des GitHub Releases tourne directement. Installez d'abord les bibliothèques runtime :",
      distro_fed_rpmfusion: "Astuce (VA-API matériel H.264 & HEVC sur AMD/Intel) : Fedora livre AV1/VP9 VA-API par défaut ; si RPM Fusion est activé, remplacez ffmpeg-free par ffmpeg --allowerasing et installez mesa-va-drivers-freeworld pour activer h264_vaapi.",
      distro_ubu_title: "Ubuntu 24.04+ / Linux Mint 22+ / Pop!_OS 24.04 / Debian 13+ (Trixie)",
      distro_ubu_desc: "Correspond exactement à l'environnement de compilation CI (Ubuntu 24.04, glibc 2.39) — installez les paquets runtime via apt puis extrayez l'archive :",
      distro_arch_title: "Arch Linux / CachyOS / EndeavourOS / Manjaro",
      distro_arch_desc: "Sur les systèmes rolling-release base Arch, installez PipeWire, FFmpeg et le pilote VA-API de votre GPU (libva-mesa-driver pour AMD, intel-media-driver pour Intel), puis extrayez l'archive :",
      distro_suse_title: "openSUSE Tumbleweed & Leap",
      distro_suse_desc: "Sur openSUSE Tumbleweed (glibc ≥ 2.39), utilisez le binaire précompilé après installation des dépendances via zypper (sur openSUSE Leap 15.x avec ancienne glibc, passez par le bundle Flatpak ou compilez depuis les sources) :",
      distro_old_title: "Stratégie différente — Ubuntu 22.04 / Debian 12 (ancienne glibc) & Distros immuables",
      distro_old_why_title: "Pourquoi l'archive binaire précompilée ne s'applique-t-elle pas partout ?",
      distro_old_why_body: "Le binaire des GitHub Releases est compilé sur Ubuntu 24.04 (glibc 2.39). Sur Ubuntu 22.04 (glibc 2.35) ou Debian 12 Bookworm (glibc 2.36), l'exécuter tel quel échoue avec GLIBC_2.38/2.39 not found. Et sur les bureaux immuables OSTree (Fedora Silverblue / Kinoite / Bazzite / SteamOS), /usr est en lecture seule.",
      distro_old_opt1: "Stratégie A (Silverblue / Kinoite / Bazzite / SteamOS / toute LTS) — Installez le bundle Flatpak autonome depuis les Releases (embarque son propre runtime Freedesktop 25.08, indépendant de la glibc hôte).",
      distro_old_opt2: "Stratégie B (Binaire natif sur Ubuntu 22.04 / Debian 12) — Compilez depuis les sources contre la glibc de votre système avec rustup :",

      ins_snap_badge: "Ubuntu & distributions snapd · Confinement strict",
      ins_snap_title: "Installer depuis le Snap Store",
      ins_snap_desc: "Embarque FFmpeg, les pilotes VA-API Mesa/Intel et le client PipeWire dans une image core24 strictement confinée.",
      ins_snap_warn_title: "Important — Limitation pour les extensions KDE & GNOME",
      ins_snap_warn_body: "Le confinement Snap strict bloque l'exposition du service D-Bus io.github.solarpush.RegionToShare sur l'hôte. Le QuickHub et le Mini-HUD flottant détaché fonctionnent parfaitement, mais si vous souhaitez l'icône dans la barre KDE Plasma ou GNOME Shell, installez plutôt le Binaire Natif ou le Flatpak.",

      ext_tag: "Étape 2 — Extensions de Barre Système",
      ext_title: "Plasmoïde KDE Plasma 6 & Extension GNOME Shell",
      ext_sub: "Sélectionnez le format avec lequel vous avez installé Region to Share pour suivre la procédure correspondante :",
      ext_tab_native: "Depuis le Binaire Natif",
      ext_tab_flatpak: "Depuis Flatpak",
      ext_tab_snap: "Depuis Snap (Limitation)",

      ext_nat_title: "Installation en 1 clic avec le Binaire Natif",
      ext_nat_desc: "En exécution native, Region to Share a directement accès à votre session (~/.local/share, kpackagetool6, gnome-extensions et systemd --user). Cliquez simplement sur Installer dans l'application (Paramètres → KDE & GNOME) ou lancez :",
      ext_nat_kde_h: "Plasmoïde KDE Plasma 6",
      ext_nat_kde_hint: "Faites ensuite clic droit sur votre barre KDE → Ajouter ou gérer des composants graphiques → ajoutez « Region to Share ».",
      ext_nat_gnome_h: "Extension GNOME Shell (46–50+)",
      ext_nat_gnome_hint: "Sous GNOME Wayland, reconnectez votre session une fois si GNOME Shell n'a pas encore détecté la nouvelle extension, puis activez-la dans l'app Extensions.",

      ext_fp_callout_title: "Pourquoi l'application Flatpak n'installe-t-elle pas l'extension directement ?",
      ext_fp_callout_body: "À l'intérieur du conteneur Flatpak, ~/.local/share pointe vers ~/.var/app/io.github.solarpush.RegionToShare/data et les outils hôtes (kpackagetool6, gnome-extensions) ne sont pas accessibles. L'installation sur votre système se fait en 2 étapes rapides :",
      ext_fp_s1_title: "1. Installer le Plasmoïde KDE ou l'extension GNOME sur votre hôte",
      ext_fp_s1_kde: "Sous KDE Plasma 6 — téléchargez org.kde.plasma.regiontoshare-<version>.plasmoid depuis les GitHub Releases (ou KDE Store / Discover) :",
      ext_fp_s1_gnome: "Sous GNOME Shell — téléchargez region-to-share@solarpush.github.io-<version>.shell-extension.zip depuis les GitHub Releases (ou extensions.gnome.org) :",
      ext_fp_s2_title: "2. Activer le pont D-Bus hôte vers Flatpak",
      ext_fp_s2_desc: "Flatpak autorise nativement io.github.solarpush.RegionToShare à exposer son nom D-Bus quand il tourne. Ce fichier de service D-Bus permet en plus au clic sur l'icône KDE/GNOME de réveiller automatiquement le Flatpak même quand l'application est fermée :",

      ext_snap_callout_title: "Pourquoi les extensions KDE & GNOME ne peuvent pas piloter le paquet Snap",
      ext_snap_callout_body: "Le Plasmoïde KDE Plasma 6 et l'extension GNOME Shell communiquent avec l'application via le bus D-Bus de session io.github.solarpush.RegionToShare. Or en confinement Snap strict :",
      ext_snap_l1: "AppArmor interdit au processus Snap confiné d'enregistrer le nom D-Bus io.github.solarpush.RegionToShare sur le bus hôte (déclarer un slot D-Bus custom bloque la publication automatique sur le Snap Store).",
      ext_snap_l2: "Le confinement strict bloque également l'écriture dans ~/.local/share/plasma/plasmoids, ~/.local/share/gnome-shell/extensions et ~/.local/share/dbus-1/services.",
      ext_snap_works_title: "Ce qui fonctionne à 100 % avec le Snap",
      ext_snap_works_body: "Toutes les fonctions intégrées marchent sans restriction : le QuickHub, la pilule Mini-HUD flottante détachée (qui offre Pause, Enregistrement Live, Stop et sélection de zone à l'écran), le Portail Wayland, la Caméra Virtuelle PipeWire et l'enregistrement FFmpeg.",
      ext_snap_switch_title: "Vous voulez l'applet dans la barre KDE Plasma ou GNOME ? Passez du Snap au Flatpak (bundle manuel depuis les Releases) ou au Binaire Natif :",

      copy_label: "Copier",
      copied_label: "Copié !",
      footer_note: "Licence MIT · Développé en Rust pour Linux (Wayland & X11)."
    }
  };

  let currentLang = "en";

  function detectInitialLang() {
    const params = new URLSearchParams(window.location.search);
    const q = params.get("lang");
    if (q === "fr" || q === "en") return q;
    const saved = localStorage.getItem("rts_lang");
    if (saved === "fr" || saved === "en") return saved;
    const nav = (navigator.language || "").toLowerCase();
    return nav.startsWith("fr") ? "fr" : "en";
  }

  function applyLang(lang) {
    currentLang = dict[lang] ? lang : "en";
    document.documentElement.lang = currentLang;
    localStorage.setItem("rts_lang", currentLang);

    const strings = dict[currentLang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (strings[key]) {
        el.textContent = strings[key];
      }
    });

    document.querySelectorAll(".copy-btn").forEach((btn) => {
      if (!btn.dataset.copied) {
        btn.textContent = strings.copy_label;
      }
    });

    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) {
      langBtn.textContent = currentLang === "fr" ? "FR · Switch to EN" : "EN · Passer en FR";
    }
  }

  function detectInitialTheme() {
    const saved = localStorage.getItem("rts_theme");
    if (saved === "light" || saved === "dark") return saved;
    return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("rts_theme", theme);
    const btn = document.getElementById("theme-toggle");
    if (btn) {
      btn.textContent = theme === "dark" ? "☀ Light" : "☾ Dark";
    }
  }

  function activateTab(group, targetId, updateHash) {
    document.querySelectorAll(`[data-tab-group="${group}"]`).forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-tab-target") === targetId);
    });
    document.querySelectorAll(`[data-panel-group="${group}"]`).forEach((panel) => {
      panel.classList.toggle("active", panel.id === targetId);
    });
    if (updateHash) {
      history.replaceState(null, "", `#${targetId}`);
    }
  }

  function routeFromHash() {
    const hash = (window.location.hash || "").replace(/^#/, "");
    if (!hash) return;

    const installMap = {
      "install-flatpak": "install-flatpak",
      "install-native": "install-native",
      "install-snap": "install-snap"
    };

    const distroMap = {
      "distro-fedora": "distro-fedora",
      "distro-ubuntu": "distro-ubuntu",
      "distro-arch": "distro-arch",
      "distro-opensuse": "distro-opensuse",
      "distro-source": "distro-source"
    };

    const extMap = {
      "native-extensions": "native-extensions",
      "flatpak-extensions": "flatpak-extensions",
      "flatpak": "flatpak-extensions",
      "snap-limitations": "snap-limitations",
      "snap": "snap-limitations"
    };

    if (installMap[hash]) {
      activateTab("install", installMap[hash], false);
      document.getElementById("install")?.scrollIntoView({ behavior: "smooth" });
    } else if (distroMap[hash]) {
      activateTab("install", "install-native", false);
      activateTab("distro", distroMap[hash], false);
      document.getElementById("install")?.scrollIntoView({ behavior: "smooth" });
    } else if (extMap[hash]) {
      activateTab("extensions", extMap[hash], false);
      document.getElementById("integrations")?.scrollIntoView({ behavior: "smooth" });
    }
  }

  document.addEventListener("DOMContentLoaded", () => {
    applyTheme(detectInitialTheme());
    applyLang(detectInitialLang());

    document.getElementById("lang-toggle")?.addEventListener("click", () => {
      applyLang(currentLang === "fr" ? "en" : "fr");
    });

    document.getElementById("theme-toggle")?.addEventListener("click", () => {
      const cur = document.documentElement.getAttribute("data-theme") || "dark";
      applyTheme(cur === "dark" ? "light" : "dark");
    });

    document.querySelectorAll("[data-tab-group]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const group = btn.getAttribute("data-tab-group");
        const target = btn.getAttribute("data-tab-target");
        activateTab(group, target, group !== "distro");
      });
    });

    document.querySelectorAll("[data-jump-ext]").forEach((link) => {
      link.addEventListener("click", (e) => {
        e.preventDefault();
        const target = link.getAttribute("data-jump-ext");
        activateTab("extensions", target, true);
        document.getElementById("integrations")?.scrollIntoView({ behavior: "smooth" });
      });
    });

    document.querySelectorAll(".copy-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const pre = btn.closest(".code-block")?.querySelector("pre");
        if (!pre) return;
        try {
          await navigator.clipboard.writeText(pre.innerText.trim());
          btn.dataset.copied = "1";
          btn.textContent = dict[currentLang].copied_label;
          setTimeout(() => {
            delete btn.dataset.copied;
            btn.textContent = dict[currentLang].copy_label;
          }, 1600);
        } catch (_) {}
      });
    });

    routeFromHash();
    window.addEventListener("hashchange", routeFromHash);

    // Dynamically sync navbar version badge & release download commands with the latest GitHub Release
    fetch("https://api.github.com/repos/solarpush/region-to-share/releases/latest")
      .then((r) => (r.ok ? r.json() : null))
      .then((release) => {
        if (!release || typeof release.tag_name !== "string") return;
        const ver = release.tag_name.replace(/^[vV]/, "").trim();
        if (!/^\d+\.\d+\.\d+/.test(ver)) return;
        const pill = document.querySelector(".version-pill");
        if (pill) pill.textContent = `v${ver}`;
        document.querySelectorAll(".code-block pre code").forEach((codeEl) => {
          codeEl.textContent = codeEl.textContent
            .replace(/region-to-share-\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?-linux-x86_64/g, `region-to-share-${ver}-linux-x86_64`)
            .replace(/region-to-share-\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?-x86_64\.flatpak/g, `region-to-share-${ver}-x86_64.flatpak`)
            .replace(/org\.kde\.plasma\.regiontoshare-\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\.plasmoid/g, `org.kde.plasma.regiontoshare-${ver}.plasmoid`)
            .replace(
              /region-to-share@solarpush\.github\.io-\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\.shell-extension\.zip/g,
              `region-to-share@solarpush\.github\.io-${ver}.shell-extension.zip`
            );
        });
      })
      .catch(() => {});
  });
})();
