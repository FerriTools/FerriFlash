(() => {
  const I18N = {
    es: {
      'nav.features': 'Características',
      'nav.screenshots': 'Capturas',
      'nav.safety': 'Seguridad',
      'nav.formats': 'Formatos y Temas',
      'nav.start': 'Empezar',
      'nav.download': 'Empezar',
      'hero.badge': '100% Rust nativo • Sin Electron • Verificación SHA-256',
      'hero.title': 'Graba imágenes de SO con <span class="gradient-text">velocidad nativa</span> y cero sustos.',
      'hero.lead': '<strong>FerriFlash</strong> sustituye las pesadas aplicaciones basadas en navegador por un binario nativo en Rust: grabación multi-destino en streaming, verificación byte a byte con SHA-256, descompresión al vuelo y protección real contra borrado accidental de discos del sistema.',
      'hero.ctaStart': 'Compilar y ejecutar',
      'hero.ctaShots': 'Ver capturas reales',
      'hero.ctaFormats': 'Explorar formatos',
      'metrics.formats': 'Formatos',
      'metrics.verify': 'Verificación',
      'metrics.themes': 'Temas',
      'metrics.langs': 'Idiomas',
      'showcase.tabMain': 'Flujo 3 pasos',
      'showcase.tabSettings': 'Ajustes y Temas',
      'showcase.main': 'Flujo limpio en 3 tarjetas: Origen, Destino y Grabación con iconos vectoriales animados y barra de título integrada.',
      'showcase.settings': 'Ventana de Ajustes con 6 paletas oscuras y claras, opciones de verificación y listado completo de licencias.',
      'feat.kicker': 'ARQUITECTURA NATIVA',
      'feat.title': 'Todo lo que necesitas para grabar USB y tarjetas SD con confianza',
      'feat.sub': 'Diseñado desde cero en Rust con egui y AnimateIcons para ofrecer respuesta instantánea, consumo mínimo de memoria y seguridad en cada escritura.',
      'feat.f1.title': 'Escritura por bloques de 1 MiB con validación criptográfica',
      'feat.f1.desc': 'Calcula la huella SHA-256 mientras escribe en uno o varios destinos simultáneamente, sincroniza cachés del kernel y relee el dispositivo para garantizar que cada byte grabado coincide exactamente con la imagen original.',
      'feat.f2.title': 'Escudo anti-borrado de discos del sistema',
      'feat.f2.desc': 'Oculta los discos del sistema por defecto, bloquea unidades protegidas contra escritura o demasiado pequeñas y exige confirmación explícita en unidades mayores de 128 GB.',
      'feat.f3.title': 'Descompresión pura en Rust y URLs remotas',
      'feat.f3.desc': 'Abre directamente archivos .gz, .bz2, .xz y .zip sin librerías C externas, clona unidades físicas o descarga imágenes desde HTTP/HTTPS con soporte para autenticación básica.',
      'feat.f4.title': '6 temas oscuros y claros + 3 idiomas',
      'feat.f4.desc': 'Elige entre Ferri, Nordic Slate y Emerald en versión oscura o clara con conmutación rápida desde la cabecera, y cambia al instante entre Español, Inglés y Catalán.',
      'feat.f5.title': 'Linux (Wayland y X11), macOS y Windows con ventana sin bordes',
      'feat.f5.desc': 'Detección nativa de discos en cada sistema operativo, iconos vectoriales animados con 0% de CPU en reposo, ventana sin bordes arrastrable con controles integrados y registro automático de icono en escritorios Wayland.',
      'gal.kicker': 'INTERFAZ REAL',
      'gal.title': 'Un espacio de trabajo cálido, técnico y sin distracciones',
      'gal.sub': 'Haz clic en cualquier captura para inspeccionarla a tamaño completo.',
      'gal.c1': 'Flujo guiado en tres pasos con arrastrar y soltar, detección automática de unidades e indicadores de estado.',
      'gal.c2': 'Panel de Ajustes con selector de los 6 temas, opciones de validación/desmontaje y pestaña Acerca de con licencias.',
      'perf.kicker': 'INGENIERÍA EN RUST',
      'perf.title': 'Rápido, ligero y predecible sin motor Chromium',
      'perf.p1.title': 'Sin runtime de navegador',
      'perf.p1.desc': 'Compila en un único ejecutable nativo frente a los más de 200 MB de un paquete Electron completo.',
      'perf.p2.title': 'Streaming constante',
      'perf.p2.desc': 'Buffer fijo de 1 MiB con cálculo decimal de velocidad (MB/s) y tiempo estimado (ETA) en tiempo real.',
      'perf.p3.title': 'Umbral de seguridad',
      'perf.p3.desc': 'Detecta imágenes de Windows, ausencia de tabla MBR/GPT/ISO-9660 y unidades grandes antes de tocar un solo sector.',
      'fmt.kicker': 'ECOSISTEMA',
      'fmt.title': '16 formatos compatibles y 6 paletas de color',
      'fmt.all': 'Todos (16)',
      'fmt.raw': 'Imágenes directas',
      'fmt.compressed': 'Comprimidos',
      'fmt.disk': 'Discos y VM',
      'fmt.themesLabel': 'Paletas incluidas:',
      'start.title': 'Empieza a grabar con FerriFlash hoy',
      'start.desc': 'Compila el proyecto en Rust para Linux, macOS o Windows con un solo comando de Cargo.',
      'footer.tagline': 'Grabador de imágenes de SO 100% en Rust con egui y AnimateIcons.',
    },
    en: {
      'nav.features': 'Features',
      'nav.screenshots': 'Screenshots',
      'nav.safety': 'Safety',
      'nav.formats': 'Formats & Themes',
      'nav.start': 'Get Started',
      'nav.download': 'Get Started',
      'hero.badge': '100% Native Rust • Zero Electron • SHA-256 Verified',
      'hero.title': 'Flash OS images at <span class="gradient-text">native speed</span>, with zero guesswork.',
      'hero.lead': '<strong>FerriFlash</strong> replaces heavyweight browser-based flashers with a pure-Rust native app: multi-target streaming writes, byte-for-byte SHA-256 verification, on-the-fly decompression, and strict system-drive safeguards.',
      'hero.ctaStart': 'Build & run',
      'hero.ctaShots': 'View real screenshots',
      'hero.ctaFormats': 'Explore formats',
      'metrics.formats': 'Formats',
      'metrics.verify': 'Verification',
      'metrics.themes': 'Themes',
      'metrics.langs': 'Languages',
      'showcase.tabMain': '3-step flow',
      'showcase.tabSettings': 'Settings & Themes',
      'showcase.main': 'Clean 3-card workflow: Source, Target, and Flash with animated vector icons and an integrated borderless titlebar.',
      'showcase.settings': 'Settings modal with 6 dark and light palettes, validation toggles, and a complete open-source licenses tab.',
      'feat.kicker': 'NATIVE ARCHITECTURE',
      'feat.title': 'Everything you need to flash USB drives and SD cards safely',
      'feat.sub': 'Built from scratch in Rust with egui and AnimateIcons for instant responsiveness, minimal memory usage, and rock-solid writes.',
      'feat.f1.title': '1 MiB chunked streaming with cryptographic validation',
      'feat.f1.desc': 'Computes SHA-256 while writing to one or multiple targets simultaneously, flushes kernel caches, and reads back every byte to guarantee an exact match.',
      'feat.f2.title': 'System-drive protection shield',
      'feat.f2.desc': 'Hides system drives by default, blocks read-only or undersized media, and requires explicit confirmation for drives larger than 128 GB.',
      'feat.f3.title': 'Pure-Rust decompression & remote URLs',
      'feat.f3.desc': 'Streams .gz, .bz2, .xz, and .zip archives directly with no external C dependencies, clones physical drives, or fetches HTTP/HTTPS URLs with Basic Auth.',
      'feat.f4.title': '6 dark & light themes + 3 languages',
      'feat.f4.desc': 'Choose between Ferri, Nordic Slate, and Emerald in dark or light mode with one-click header toggling, and switch live between Spanish, English, and Catalan.',
      'feat.f5.title': 'Linux (Wayland & X11), macOS, and Windows borderless UI',
      'feat.f5.desc': 'Native drive scanning per OS, 0%-idle-CPU animated vector icons, draggable borderless window with integrated controls, and automatic Wayland taskbar icon registration.',
      'gal.kicker': 'REAL INTERFACE',
      'gal.title': 'A warm, focused engineering workspace',
      'gal.sub': 'Click any screenshot to inspect it at full size.',
      'gal.c1': 'Guided three-step workflow with drag-and-drop image loading, live drive detection, and status indicators.',
      'gal.c2': 'Settings panel with 6 color themes, verification/unmount toggles, and an About tab listing all crate licenses.',
      'perf.kicker': 'RUST ENGINEERING',
      'perf.title': 'Fast, lightweight, and predictable without Chromium',
      'perf.p1.title': 'No browser runtime',
      'perf.p1.desc': 'Compiles to a single native binary instead of bundling a 200+ MB Electron runtime.',
      'perf.p2.title': 'Steady streaming',
      'perf.p2.desc': 'Fixed 1 MiB buffer with live decimal throughput (MB/s) and real-time ETA calculation.',
      'perf.p3.title': 'Safety threshold',
      'perf.p3.desc': 'Flags Windows ISOs, missing MBR/GPT/ISO-9660 headers, and >128 GB drives before writing a single sector.',
      'fmt.kicker': 'ECOSYSTEM',
      'fmt.title': '16 supported formats and 6 studio color palettes',
      'fmt.all': 'All (16)',
      'fmt.raw': 'Raw images',
      'fmt.compressed': 'Compressed',
      'fmt.disk': 'Disk & VM',
      'fmt.themesLabel': 'Included palettes:',
      'start.title': 'Start flashing with FerriFlash today',
      'start.desc': 'Build the pure-Rust desktop app for Linux, macOS, or Windows with a single Cargo command.',
      'footer.tagline': '100% pure-Rust OS image flasher powered by egui and AnimateIcons.',
    },
    ca: {
      'nav.features': 'Característiques',
      'nav.screenshots': 'Captures',
      'nav.safety': 'Seguretat',
      'nav.formats': 'Formats i Temes',
      'nav.start': 'Començar',
      'nav.download': 'Començar',
      'hero.badge': '100% Rust natiu • Sense Electron • Verificació SHA-256',
      'hero.title': 'Grava imatges de SO amb <span class="gradient-text">velocitat nativa</span> i zero ensurts.',
      'hero.lead': '<strong>FerriFlash</strong> substitueix les aplicacions pesades basades en navegador per un binari natiu en Rust: gravació multi-destí en streaming, verificació byte a byte amb SHA-256, descompressió al vol i protecció real contra l\'esborrat accidental de discos del sistema.',
      'hero.ctaStart': 'Compilar i executar',
      'hero.ctaShots': 'Veure captures reals',
      'hero.ctaFormats': 'Explorar formats',
      'metrics.formats': 'Formats',
      'metrics.verify': 'Verificació',
      'metrics.themes': 'Temes',
      'metrics.langs': 'Idiomes',
      'showcase.tabMain': 'Flux 3 passos',
      'showcase.tabSettings': 'Ajustos i Temes',
      'showcase.main': 'Flux net en 3 targetes: Origen, Destí i Gravació amb icones vectorials animades i barra de títol integrada.',
      'showcase.settings': 'Finestra d\'Ajustos amb 6 paletes fosques i clares, opcions de verificació i llistat complet de llicències.',
      'feat.kicker': 'ARQUITECTURA NATIVA',
      'feat.title': 'Tot el que necessites per gravar USB i targetes SD amb confiança',
      'feat.sub': 'Dissenyat des de zero en Rust amb egui i AnimateIcons per oferir resposta instantània, consum mínim de memòria i seguretat en cada escriptura.',
      'feat.f1.title': 'Escriptura per blocs d\'1 MiB amb validació criptogràfica',
      'feat.f1.desc': 'Calcula l\'empremta SHA-256 mentre escriu en un o diversos destins simultàniament, sincronitza la memòria cau del kernel i rellegeix el dispositiu per garantir una coincidència exacta.',
      'feat.f2.title': 'Escut anti-esborrat de discos del sistema',
      'feat.f2.desc': 'Oculta els discos del sistema per defecte, bloqueja unitats protegides contra escriptura o massa petites i exigeix confirmació explícita en unitats majors de 128 GB.',
      'feat.f3.title': 'Descompressió pura en Rust i URLs remotes',
      'feat.f3.desc': 'Obre directament fitxers .gz, .bz2, .xz i .zip sense llibreries C externes, clona unitats físiques o descarrega imatges des d\'HTTP/HTTPS amb autenticació bàsica.',
      'feat.f4.title': '6 temes foscos i clars + 3 idiomes',
      'feat.f4.desc': 'Tria entre Ferri, Nordic Slate i Emerald en versió fosca o clara amb commutació ràpida des de la capçalera, i canvia a l\'instant entre Espanyol, Anglès i Català.',
      'feat.f5.title': 'Linux (Wayland i X11), macOS i Windows amb finestra sense vores',
      'feat.f5.desc': 'Detecció nativa de discos a cada sistema operatiu, icones vectorials animades amb 0% de CPU en repòs, finestra sense vores arrossegable i registre automàtic d\'icona a Wayland.',
      'gal.kicker': 'INTERFÍCIE REAL',
      'gal.title': 'Un espai de treball càlid, tècnic i sense distraccions',
      'gal.sub': 'Fes clic a qualsevol captura per inspeccionar-la a mida completa.',
      'gal.c1': 'Flux guiat en tres passos amb arrossegar i deixar anar, detecció automàtica d\'unitats i indicadors d\'estat.',
      'gal.c2': 'Panell d\'Ajustos amb selector dels 6 temes, opcions de validació/desmuntatge i pestanya Quant a amb llicències.',
      'perf.kicker': 'ENGINYERIA EN RUST',
      'perf.title': 'Ràpid, lleuger i predictible sense motor Chromium',
      'perf.p1.title': 'Sense runtime de navegador',
      'perf.p1.desc': 'Compila en un únic executable natiu enfront dels més de 200 MB d\'un paquet Electron complet.',
      'perf.p2.title': 'Streaming constant',
      'perf.p2.desc': 'Buffer fix d\'1 MiB amb càlcul decimal de velocitat (MB/s) i temps estimat (ETA) en temps real.',
      'perf.p3.title': 'Llindar de seguretat',
      'perf.p3.desc': 'Detecta imatges de Windows, absència de taula MBR/GPT/ISO-9660 i unitats grans abans de tocar cap sector.',
      'fmt.kicker': 'ECOSISTEMA',
      'fmt.title': '16 formats compatibles i 6 paletes de color',
      'fmt.all': 'Tots (16)',
      'fmt.raw': 'Imatges directes',
      'fmt.compressed': 'Comprimits',
      'fmt.disk': 'Discos i VM',
      'fmt.themesLabel': 'Paletes incloses:',
      'start.title': 'Comença a gravar amb FerriFlash avui',
      'start.desc': 'Compila el projecte en Rust per a Linux, macOS o Windows amb una sola comanda de Cargo.',
      'footer.tagline': 'Gravador d\'imatges de SO 100% en Rust amb egui i AnimateIcons.',
    },
  };

  // Language switcher
  let currentLang = 'es';
  try {
    const savedLang = localStorage.getItem('ferriflash-lang');
    if (savedLang && I18N[savedLang]) currentLang = savedLang;
  } catch (_) {}

  function applyLang(lang) {
    currentLang = I18N[lang] ? lang : 'es';
    document.documentElement.lang = currentLang;
    const dict = I18N[currentLang];
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (dict[key]) el.textContent = dict[key];
    });
    document.querySelectorAll('[data-i18n-html]').forEach((el) => {
      const key = el.getAttribute('data-i18n-html');
      if (dict[key]) el.innerHTML = dict[key];
    });
    document.querySelectorAll('.lang-btn').forEach((btn) => {
      const active = btn.dataset.lang === currentLang;
      btn.classList.toggle('active', active);
      btn.setAttribute('aria-pressed', String(active));
    });
    const activeTab = document.querySelector('.tab-btn.active');
    if (activeTab) {
      const capKey = activeTab.dataset.captionKey;
      const capEl = document.getElementById('hero-shot-caption');
      if (capEl && dict[capKey]) capEl.textContent = dict[capKey];
    }
    try {
      localStorage.setItem('ferriflash-lang', currentLang);
    } catch (_) {}
  }

  document.querySelectorAll('.lang-btn').forEach((btn) => {
    btn.addEventListener('click', () => applyLang(btn.dataset.lang));
  });
  applyLang(currentLang);

  // Dark / Light / Auto theme toggle following Modern Web Guidance
  const metaScheme = document.querySelector('meta[name="color-scheme"]');
  const themeBtn = document.getElementById('theme-toggle');
  const themeIcon = document.getElementById('theme-icon');
  const themeLabel = document.getElementById('theme-label');
  const STATES = ['light dark', 'dark', 'light'];

  function syncThemeUI() {
    const val = metaScheme.content;
    if (val === 'dark') {
      themeIcon.textContent = '☾';
      themeLabel.textContent = 'Dark';
    } else if (val === 'light') {
      themeIcon.textContent = '☀';
      themeLabel.textContent = 'Light';
    } else {
      themeIcon.textContent = '◐';
      themeLabel.textContent = 'Auto';
    }
  }

  themeBtn.addEventListener('click', () => {
    const next = STATES[(STATES.indexOf(metaScheme.content) + 1) % STATES.length];
    metaScheme.content = next;
    try {
      if (next === 'light dark') {
        localStorage.removeItem('ferriflash-color-scheme');
      } else {
        localStorage.setItem('ferriflash-color-scheme', next);
      }
    } catch (_) {}
    syncThemeUI();
  });

  window.addEventListener('storage', (e) => {
    if (e.key === 'ferriflash-color-scheme') {
      metaScheme.content = e.newValue === 'light' || e.newValue === 'dark' ? e.newValue : 'light dark';
      syncThemeUI();
    }
  });
  syncThemeUI();

  // Hero showcase tabs
  const heroImg = document.getElementById('hero-shot-img');
  const heroCaption = document.getElementById('hero-shot-caption');
  const heroTrigger = heroImg.closest('.lightbox-trigger');

  document.querySelectorAll('.tab-btn').forEach((tab) => {
    tab.addEventListener('click', () => {
      document.querySelectorAll('.tab-btn').forEach((t) => {
        t.classList.remove('active');
        t.setAttribute('aria-selected', 'false');
      });
      tab.classList.add('active');
      tab.setAttribute('aria-selected', 'true');
      heroImg.src = tab.dataset.shot;
      heroTrigger.dataset.lightboxSrc = tab.dataset.shot;
      const key = tab.dataset.captionKey;
      if (I18N[currentLang][key]) heroCaption.textContent = I18N[currentLang][key];
    });
  });

  // Format filter pills
  document.querySelectorAll('.filter-pill').forEach((pill) => {
    pill.addEventListener('click', () => {
      document.querySelectorAll('.filter-pill').forEach((p) => p.classList.remove('active'));
      pill.classList.add('active');
      const filter = pill.dataset.filter;
      document.querySelectorAll('#format-list li').forEach((li) => {
        li.hidden = filter !== 'all' && li.dataset.cat !== filter;
      });
    });
  });

  // Native <dialog closedby="any"> lightbox + mandatory Safari light-dismiss fallback
  const lightbox = document.getElementById('lightbox');
  const lightboxImg = document.getElementById('lightbox-img');
  const lightboxCaption = document.getElementById('lightbox-caption');

  document.querySelectorAll('.lightbox-trigger').forEach((trigger) => {
    trigger.addEventListener('click', () => {
      const src = trigger.dataset.lightboxSrc || trigger.querySelector('img')?.src;
      const caption = trigger.closest('figure')?.querySelector('figcaption')?.textContent || 'FerriFlash';
      if (!src) return;
      lightboxImg.src = src;
      lightboxImg.alt = caption;
      lightboxCaption.textContent = caption;
      lightbox.showModal();
    });
  });

  if (!('closedBy' in HTMLDialogElement.prototype)) {
    lightbox.addEventListener('click', (event) => {
      if (event.target !== lightbox) return;
      const rect = lightbox.getBoundingClientRect();
      const inside =
        rect.top <= event.clientY &&
        event.clientY <= rect.top + rect.height &&
        rect.left <= event.clientX &&
        event.clientX <= rect.left + rect.width;
      if (!inside) lightbox.close();
    });
  }

  // Scroll reveal respecting prefers-reduced-motion
  if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches && 'IntersectionObserver' in window) {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12 },
    );
    document.querySelectorAll('.reveal').forEach((el) => observer.observe(el));
  } else {
    document.querySelectorAll('.reveal').forEach((el) => el.classList.add('is-visible'));
  }
})();
