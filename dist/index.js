// src/messages.ts
var en = { language: "Language", open: "Open", close: "Close", save: "Save", cancel: "Cancel", loading: "Loading", signIn: "Sign in", createAccount: "Create account", support: "Support", help: "Help", liveChat: "Live chat", home: "Home", services: "Services", products: "Products", contact: "Contact us" };
var COMMON_MESSAGES = {
  en,
  fr: { language: "Langue", open: "Ouvrir", close: "Fermer", save: "Enregistrer", cancel: "Annuler", loading: "Chargement", signIn: "Se connecter", createAccount: "Créer un compte", support: "Support", help: "Aide", liveChat: "Chat en direct", home: "Accueil", services: "Services", products: "Produits", contact: "Nous contacter" },
  es: { language: "Idioma", open: "Abrir", close: "Cerrar", save: "Guardar", cancel: "Cancelar", loading: "Cargando", signIn: "Iniciar sesión", createAccount: "Crear cuenta", support: "Soporte", help: "Ayuda", liveChat: "Chat en vivo", home: "Inicio", services: "Servicios", products: "Productos", contact: "Contáctanos" },
  pt: { language: "Idioma", open: "Abrir", close: "Fechar", save: "Guardar", cancel: "Cancelar", loading: "A carregar", signIn: "Iniciar sessão", createAccount: "Criar conta", support: "Suporte", help: "Ajuda", liveChat: "Chat em direto", home: "Início", services: "Serviços", products: "Produtos", contact: "Contacte-nos" },
  de: { language: "Sprache", open: "Öffnen", close: "Schließen", save: "Speichern", cancel: "Abbrechen", loading: "Wird geladen", signIn: "Anmelden", createAccount: "Konto erstellen", support: "Support", help: "Hilfe", liveChat: "Live-Chat", home: "Startseite", services: "Dienste", products: "Produkte", contact: "Kontakt" },
  "zh-Hans": { language: "语言", open: "打开", close: "关闭", save: "保存", cancel: "取消", loading: "加载中", signIn: "登录", createAccount: "创建账户", support: "支持", help: "帮助", liveChat: "在线聊天", home: "首页", services: "服务", products: "产品", contact: "联系我们" },
  ar: { language: "اللغة", open: "فتح", close: "إغلاق", save: "حفظ", cancel: "إلغاء", loading: "جار التحميل", signIn: "تسجيل الدخول", createAccount: "إنشاء حساب", support: "الدعم", help: "المساعدة", liveChat: "الدردشة المباشرة", home: "الرئيسية", services: "الخدمات", products: "المنتجات", contact: "اتصل بنا" },
  hi: { language: "भाषा", open: "खोलें", close: "बंद करें", save: "सहेजें", cancel: "रद्द करें", loading: "लोड हो रहा है", signIn: "साइन इन", createAccount: "खाता बनाएं", support: "सहायता", help: "सहायता", liveChat: "लाइव चैट", home: "होम", services: "सेवाएं", products: "उत्पाद", contact: "संपर्क करें" },
  bn: { language: "ভাষা", open: "খুলুন", close: "বন্ধ করুন", save: "সংরক্ষণ", cancel: "বাতিল", loading: "লোড হচ্ছে", signIn: "সাইন ইন", createAccount: "অ্যাকাউন্ট তৈরি করুন", support: "সহায়তা", help: "সহায়তা", liveChat: "লাইভ চ্যাট", home: "হোম", services: "সেবা", products: "পণ্য", contact: "যোগাযোগ করুন" },
  id: { language: "Bahasa", open: "Buka", close: "Tutup", save: "Simpan", cancel: "Batal", loading: "Memuat", signIn: "Masuk", createAccount: "Buat akun", support: "Dukungan", help: "Bantuan", liveChat: "Chat langsung", home: "Beranda", services: "Layanan", products: "Produk", contact: "Hubungi kami" },
  ja: { language: "言語", open: "開く", close: "閉じる", save: "保存", cancel: "キャンセル", loading: "読み込み中", signIn: "サインイン", createAccount: "アカウントを作成", support: "サポート", help: "ヘルプ", liveChat: "ライブチャット", home: "ホーム", services: "サービス", products: "製品", contact: "お問い合わせ" },
  ru: { language: "Язык", open: "Открыть", close: "Закрыть", save: "Сохранить", cancel: "Отмена", loading: "Загрузка", signIn: "Войти", createAccount: "Создать аккаунт", support: "Поддержка", help: "Помощь", liveChat: "Онлайн-чат", home: "Главная", services: "Сервисы", products: "Продукты", contact: "Связаться с нами" },
  it: { language: "Lingua", open: "Apri", close: "Chiudi", save: "Salva", cancel: "Annulla", loading: "Caricamento", signIn: "Accedi", createAccount: "Crea account", support: "Supporto", help: "Aiuto", liveChat: "Chat dal vivo", home: "Home", services: "Servizi", products: "Prodotti", contact: "Contattaci" },
  ko: { language: "언어", open: "열기", close: "닫기", save: "저장", cancel: "취소", loading: "로드 중", signIn: "로그인", createAccount: "계정 만들기", support: "지원", help: "도움말", liveChat: "실시간 채팅", home: "홈", services: "서비스", products: "제품", contact: "문의하기" },
  tr: { language: "Dil", open: "Aç", close: "Kapat", save: "Kaydet", cancel: "İptal", loading: "Yükleniyor", signIn: "Giriş yap", createAccount: "Hesap oluştur", support: "Destek", help: "Yardım", liveChat: "Canlı sohbet", home: "Ana sayfa", services: "Hizmetler", products: "Ürünler", contact: "Bize ulaşın" },
  vi: { language: "Ngôn ngữ", open: "Mở", close: "Đóng", save: "Lưu", cancel: "Hủy", loading: "Đang tải", signIn: "Đăng nhập", createAccount: "Tạo tài khoản", support: "Hỗ trợ", help: "Trợ giúp", liveChat: "Trò chuyện trực tiếp", home: "Trang chủ", services: "Dịch vụ", products: "Sản phẩm", contact: "Liên hệ" },
  ur: { language: "زبان", open: "کھولیں", close: "بند کریں", save: "محفوظ کریں", cancel: "منسوخ", loading: "لوڈ ہو رہا ہے", signIn: "سائن اِن", createAccount: "اکاؤنٹ بنائیں", support: "مدد", help: "مدد", liveChat: "لائیو چیٹ", home: "ہوم", services: "خدمات", products: "مصنوعات", contact: "رابطہ کریں" },
  nl: { language: "Taal", open: "Openen", close: "Sluiten", save: "Opslaan", cancel: "Annuleren", loading: "Laden", signIn: "Inloggen", createAccount: "Account maken", support: "Ondersteuning", help: "Hulp", liveChat: "Livechat", home: "Home", services: "Diensten", products: "Producten", contact: "Neem contact op" },
  pl: { language: "Język", open: "Otwórz", close: "Zamknij", save: "Zapisz", cancel: "Anuluj", loading: "Ładowanie", signIn: "Zaloguj się", createAccount: "Utwórz konto", support: "Pomoc", help: "Pomoc", liveChat: "Czat na żywo", home: "Strona główna", services: "Usługi", products: "Produkty", contact: "Skontaktuj się" },
  fa: { language: "زبان", open: "باز کردن", close: "بستن", save: "ذخیره", cancel: "لغو", loading: "در حال بارگذاری", signIn: "ورود", createAccount: "ایجاد حساب", support: "پشتیبانی", help: "راهنما", liveChat: "گفتگوی زنده", home: "خانه", services: "خدمات", products: "محصولات", contact: "تماس با ما" },
  ta: { language: "மொழி", open: "திற", close: "மூடு", save: "சேமி", cancel: "ரத்துசெய்", loading: "ஏற்றுகிறது", signIn: "உள்நுழை", createAccount: "கணக்கை உருவாக்கு", support: "ஆதரவு", help: "உதவி", liveChat: "நேரடி அரட்டை", home: "முகப்பு", services: "சேவைகள்", products: "தயாரிப்புகள்", contact: "தொடர்பு கொள்ள" },
  te: { language: "భాష", open: "తెరువు", close: "మూసివేయి", save: "సేవ్ చేయి", cancel: "రద్దు చేయి", loading: "లోడ్ అవుతోంది", signIn: "సైన్ ఇన్", createAccount: "ఖాతా సృష్టించండి", support: "సపోర్ట్", help: "సహాయం", liveChat: "లైవ్ చాట్", home: "హోమ్", services: "సేవలు", products: "ఉత్పత్తులు", contact: "సంప్రదించండి" },
  mr: { language: "भाषा", open: "उघडा", close: "बंद करा", save: "जतन करा", cancel: "रद्द करा", loading: "लोड होत आहे", signIn: "साइन इन", createAccount: "खाते तयार करा", support: "सहाय्य", help: "मदत", liveChat: "लाइव्ह चॅट", home: "मुख्यपृष्ठ", services: "सेवा", products: "उत्पादने", contact: "संपर्क करा" },
  gu: { language: "ભાષા", open: "ખોલો", close: "બંધ કરો", save: "સાચવો", cancel: "રદ કરો", loading: "લોડ થઈ રહ્યું છે", signIn: "સાઇન ઇન", createAccount: "ખાતું બનાવો", support: "સપોર્ટ", help: "મદદ", liveChat: "લાઇવ ચેટ", home: "હોમ", services: "સેવાઓ", products: "ઉત્પાદનો", contact: "સંપર્ક કરો" },
  pa: { language: "ਭਾਸ਼ਾ", open: "ਖੋਲ੍ਹੋ", close: "ਬੰਦ ਕਰੋ", save: "ਸੰਭਾਲੋ", cancel: "ਰੱਦ ਕਰੋ", loading: "ਲੋਡ ਹੋ ਰਿਹਾ ਹੈ", signIn: "ਸਾਈਨ ਇਨ", createAccount: "ਖਾਤਾ ਬਣਾਓ", support: "ਸਹਾਇਤਾ", help: "ਮਦਦ", liveChat: "ਲਾਈਵ ਚੈਟ", home: "ਹੋਮ", services: "ਸੇਵਾਵਾਂ", products: "ਉਤਪਾਦ", contact: "ਸੰਪਰਕ ਕਰੋ" }
};

// src/index.ts
var SUPPORTED_LOCALES = [
  "en",
  "fr",
  "es",
  "pt",
  "de",
  "zh-Hans",
  "ar",
  "hi",
  "bn",
  "id",
  "ja",
  "ru",
  "it",
  "ko",
  "tr",
  "vi",
  "ur",
  "nl",
  "pl",
  "fa",
  "ta",
  "te",
  "mr",
  "gu",
  "pa"
];
var DEFAULT_LOCALE = "en";
var LOCALE_COOKIE = "kh_locale";
var RTL_LOCALES = new Set(["ar", "fa", "ur"]);
var LOCALES = [
  { code: "en", flag: "\uD83C\uDDEC\uD83C\uDDE7", label: "English", nativeLabel: "English" },
  { code: "fr", flag: "\uD83C\uDDEB\uD83C\uDDF7", label: "French", nativeLabel: "Français" },
  { code: "es", flag: "\uD83C\uDDEA\uD83C\uDDF8", label: "Spanish", nativeLabel: "Español" },
  { code: "pt", flag: "\uD83C\uDDF5\uD83C\uDDF9", label: "Portuguese", nativeLabel: "Português" },
  { code: "de", flag: "\uD83C\uDDE9\uD83C\uDDEA", label: "German", nativeLabel: "Deutsch" },
  { code: "zh-Hans", flag: "\uD83C\uDDE8\uD83C\uDDF3", label: "Chinese Simplified", nativeLabel: "简体中文" },
  { code: "ar", flag: "\uD83C\uDDF8\uD83C\uDDE6", label: "Arabic", nativeLabel: "العربية" },
  { code: "hi", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Hindi", nativeLabel: "हिन्दी" },
  { code: "bn", flag: "\uD83C\uDDE7\uD83C\uDDE9", label: "Bengali", nativeLabel: "বাংলা" },
  { code: "id", flag: "\uD83C\uDDEE\uD83C\uDDE9", label: "Indonesian", nativeLabel: "Bahasa Indonesia" },
  { code: "ja", flag: "\uD83C\uDDEF\uD83C\uDDF5", label: "Japanese", nativeLabel: "日本語" },
  { code: "ru", flag: "\uD83C\uDDF7\uD83C\uDDFA", label: "Russian", nativeLabel: "Русский" },
  { code: "it", flag: "\uD83C\uDDEE\uD83C\uDDF9", label: "Italian", nativeLabel: "Italiano" },
  { code: "ko", flag: "\uD83C\uDDF0\uD83C\uDDF7", label: "Korean", nativeLabel: "한국어" },
  { code: "tr", flag: "\uD83C\uDDF9\uD83C\uDDF7", label: "Turkish", nativeLabel: "Türkçe" },
  { code: "vi", flag: "\uD83C\uDDFB\uD83C\uDDF3", label: "Vietnamese", nativeLabel: "Tiếng Việt" },
  { code: "ur", flag: "\uD83C\uDDF5\uD83C\uDDF0", label: "Urdu", nativeLabel: "اردو" },
  { code: "nl", flag: "\uD83C\uDDF3\uD83C\uDDF1", label: "Dutch", nativeLabel: "Nederlands" },
  { code: "pl", flag: "\uD83C\uDDF5\uD83C\uDDF1", label: "Polish", nativeLabel: "Polski" },
  { code: "fa", flag: "\uD83C\uDDEE\uD83C\uDDF7", label: "Persian / Farsi", nativeLabel: "فارسی" },
  { code: "ta", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Tamil", nativeLabel: "தமிழ்" },
  { code: "te", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Telugu", nativeLabel: "తెలుగు" },
  { code: "mr", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Marathi", nativeLabel: "मराठी" },
  { code: "gu", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Gujarati", nativeLabel: "ગુજરાતી" },
  { code: "pa", flag: "\uD83C\uDDEE\uD83C\uDDF3", label: "Punjabi", nativeLabel: "ਪੰਜਾਬੀ" }
];
var supported = new Set(SUPPORTED_LOCALES);
var legacyAliases = { zh: "zh-Hans", "zh-cn": "zh-Hans", "zh-sg": "zh-Hans" };
function normalizeLocale(value) {
  const raw = String(value || "").trim();
  if (supported.has(raw))
    return raw;
  const lower = raw.toLowerCase();
  if (legacyAliases[lower])
    return legacyAliases[lower];
  const language = lower.split(/[-_]/)[0];
  return supported.has(language) ? language : null;
}
function resolveLocale(...candidates) {
  for (const candidate of candidates) {
    if (Array.isArray(candidate)) {
      const resolved2 = resolveLocale(...candidate);
      if (resolved2 !== DEFAULT_LOCALE)
        return resolved2;
      continue;
    }
    const resolved = normalizeLocale(candidate);
    if (resolved)
      return resolved;
  }
  return DEFAULT_LOCALE;
}
function isRtl(locale) {
  const normalized = normalizeLocale(locale);
  return normalized ? RTL_LOCALES.has(normalized) : false;
}
function localeCookie(locale, domain) {
  const scope = domain ? `; Domain=${domain}` : "";
  return `${LOCALE_COOKIE}=${encodeURIComponent(locale)}; Path=/; Max-Age=31536000; SameSite=Lax; Secure${scope}`;
}
export {
  COMMON_MESSAGES,
  DEFAULT_LOCALE,
  LOCALES,
  LOCALE_COOKIE,
  RTL_LOCALES,
  SUPPORTED_LOCALES,
  isRtl,
  localeCookie,
  normalizeLocale,
  resolveLocale
};
