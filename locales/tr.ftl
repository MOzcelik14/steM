# steM. Türkçe yerelleştirme dosyası

app-title = steM.
app-tagline = Tahribatsız Ses Düzenleyici ve Karıştırıcı

# Menü Çubuğu - Dosya
menu-file = Dosya
menu-file-new = Yeni Proje
menu-file-open = Proje Aç...
menu-file-save = Projeyi Kaydet
menu-file-save-as = Projeyi Farklı Kaydet...
menu-file-import-audio = Ses İçe Aktar...
menu-file-export = Dışa Aktar...
menu-file-export-selection = Seçimi Dışa Aktar...
menu-file-preferences = Tercihler...
menu-file-exit = Çıkış

# Menü Çubuğu - Düzenle
menu-edit = Düzenle
menu-edit-undo = Geri Al
menu-edit-redo = Yinele
menu-edit-cut = Kes
menu-edit-copy = Kopyala
menu-edit-paste = Yapıştır
menu-edit-delete = Sil
menu-edit-split = Oynatma Başından Böl
menu-edit-select-all = Tümünü Seç
menu-edit-deselect = Seçimi Kaldır

# Menü Çubuğu - Görünüm
menu-view = Görünüm
menu-view-zoom-in = Yakınlaştır
menu-view-zoom-out = Uzaklaştır
menu-view-zoom-fit = Ekrana Sığdır
menu-view-reset-zoom = Yakınlaştırmayı Sıfırla
menu-view-toggle-mixer = Karıştırıcı
menu-view-toggle-spectrogram = Spektrogram
menu-view-toggle-meters = Seviye Göstergeleri
menu-view-toggle-history = Geçmiş

# Menü Çubuğu - İz
menu-track = İz
menu-track-add-audio = Ses İzi Ekle
menu-track-duplicate = İzi Çoğalt
menu-track-delete = İzi Sil
menu-track-mute-all = Tüm İzleri Sustur
menu-track-unmute-all = Tüm İzlerin Sesini Aç

# Menü Çubuğu - Yardım
menu-help = Yardım
menu-help-documentation = Belgeler
menu-help-about = steM. Hakkında

# Aktarım Denetimleri (Transport)
transport-play = Oynat
transport-pause = Duraklat
transport-stop = Durdur
transport-record = Kayıt
transport-loop = Döngüsel Çalma
transport-timecode = Zaman
transport-samples = Örnek
transport-tempo = Tempo (BPM)
transport-time-signature = Ölçü
transport-master-volume = Ana Ses Düzeyi

# İz Başlıkları ve Denetimleri
track-header-mute = M
track-header-solo = S
track-header-arm = R
track-header-volume = Ses Düzeyi
track-header-pan = Denge
track-header-effects = Efektler
track-header-add-clip = İz Klibi Ekle
track-default-name = İz { $number }
track-master-name = Ana Çıkış

# Klip İşlemleri
clip-fade-in = Açma (Fade In)
clip-fade-out = Kısma (Fade Out)
clip-gain = Klip Kazancı
clip-split = Böl
clip-trim = Kırp

# Karıştırıcı Paneli (Mixer)
mixer-title = Karıştırıcı
mixer-track-label = İz
mixer-master-label = Ana Çıkış
mixer-fader = Potansiyometre
mixer-pan-center = Merkez
mixer-pan-left = Sol %{ $value }
mixer-pan-right = Sağ %{ $value }
mixer-peak = Tepe Değeri (Peak)
mixer-rms = RMS
mixer-lufs = LUFS

# Ses DSP ve Efektler
effect-equalizer = Ekolayzır
effect-compressor = Kompresör
effect-limiter = Sınırlayıcı
effect-reverb = Yankı
effect-delay = Gecikme
effect-noise-reduction = Gürültü Azaltma
effect-normalize = Normalleştir
effect-gain = Kazanç
effect-threshold = Eşik
effect-ratio = Oran
effect-attack = Saldırı (Attack)
effect-release = Bırakma (Release)
effect-makeup-gain = Telafi Kazancı
effect-frequency = Frekans
effect-q-factor = Q Faktörü
effect-dry-wet = Kuru / Islak

# Görünümler
view-waveform = Dalga Biçimi
view-spectrogram = Spektrogram
view-history-title = Düzenleme Geçmişi
view-no-history = Henüz işlem yapılmadı

# İletişim Pencereleri ve Ayarlar
dialog-about-title = steM. Hakkında
dialog-about-description = steM. yüksek performanslı, tahribatsız bir ses düzenleme ve çok kanallı karıştırma istasyonudur.
dialog-about-license = Lisans: GNU Genel Kamu Lisansı v3.0
dialog-about-built-with = Rust, egui, cpal, symphonia, hound, flacenc, rubato ve realfft ile geliştirilmiştir.
dialog-preferences-title = Tercihler
dialog-preferences-language = Dil
dialog-preferences-audio-device = Çıkış Aygıtı
dialog-preferences-sample-rate = Örnekleme Hızı
dialog-preferences-buffer-size = Arabellek Boyutu
dialog-preferences-latency = Tahmini Gecikme
dialog-close = Kapat
dialog-apply = Uygula
dialog-cancel = İptal
dialog-unsaved-changes-title = Kaydedilmemiş Değişiklikler
dialog-unsaved-changes-message = Projenizde kaydedilmemiş değişiklikler var. Çıkmadan önce kaydetmek istiyor musunuz?
dialog-save = Kaydet
dialog-dont-save = Kaydetmeden Çık

# Dışa Aktarma Penceresi
export-title = Sesi Dışa Aktar
export-format = Biçim
export-format-wav = WAV (Kayıpsız PCM)
export-format-flac = FLAC (Kayıpsız Sıkıştırılmış)
export-format-mp3 = MP3 (MPEG Katman-3)
export-sample-rate = Örnekleme Hızı
export-bit-depth = Bit Derinliği
export-16bit = 16-bit Tamsayı
export-24bit = 24-bit Tamsayı
export-32bit-float = 32-bit Kayan Nokta
export-dither = TPDF Dither
export-dither-enabled = Etkin (Bit derinliği azaltma için önerilir)
export-dither-disabled = Devre Dışı
export-normalize-before = Dışa Aktarmadan Önce Normalleştir
export-target-lufs = Hedef Ses Gürlüğü (LUFS)
export-range = Aralık
export-range-entire = Tüm Proje
export-range-selection = Zaman Seçimi
export-btn-start = Dışa Aktar
export-btn-cancel = Dışa Aktarmayı İptal Et
export-btn-browse = Gözat...
export-status-in-progress = Ses dışa aktarılıyor...
export-status-success = Dışa aktarma başarıyla tamamlandı!
export-status-cancelled = Dışa aktarma kullanıcı tarafından iptal edildi.
export-status-error = Dışa aktarma başarısız oldu: { $reason }

# Durum Çubuğu ve Bildirimler
status-ready = Hazır
status-playing = Oynatılıyor
status-paused = Duraklatıldı
status-recording = Kayıt Yapılıyor
status-loading = Ses yükleniyor...
status-generating-peaks = Dalga biçimi önbelleği oluşturuluyor...
status-project-saved = Proje başarıyla kaydedildi.
status-imported-file = { $filename } içe aktarıldı

# Birimler ve Biçimlendirme
unit-db = dB
unit-hz = Hz
unit-khz = kHz
unit-ms = ms
unit-sec = sn
unit-samples = örnek
unit-bpm = BPM

# Gelişmiş Zaman Kodu ve Izgara
transport-mode-timecode = Zaman (DD:SS.mmm)
transport-mode-smpte = SMPTE (SS:DD:SS:KK)
transport-mode-bars = Ölçü ve Vuruş (Ölçü.Vuruş.Tik)
transport-mode-samples = Örnek (Mutlak)

# Etkileşimli Efektler ve Görselleştiriciler
effect-eq-title = Parametrik Ekolayzır
effect-comp-title = Dinamik Kompresör
effect-band-lowshelf = Alçak Raf (Low Shelf)
effect-band-peaking = Çan (Peaking)
effect-band-highshelf = Yüksek Raf (High Shelf)
effect-band-highpass = Yüksek Geçiren
effect-band-lowpass = Alçak Geçiren
effect-band-bypass = Devre Dışı (Bypass)
track-add-effect = Efekt Ekle...
track-effects-rack = Efekt Rafı

# Demo Oturumu ve Kayıt
menu-file-load-demo = Tanıtım Oturumunu Yükle
status-demo-loaded = Tanıtım çok kanallı oturumu yüklendi!
status-recording-armed = Kayıt için hazırlandı
status-recording-saved = Kayıt yeni klip olarak kaydedildi
recording-input-device = Giriş Aygıtı
recording-armed-track = Kayıt için silahlandırıldı

# Dalga Formu Düzenleyici Modu
view-mode-multitrack = Çok Kanallı
view-mode-waveform = Dalga Formu Düzenleyici
menu-file-open-waveform = Dalga Formu Düzenleyicide Aç...
waveform-title = Dalga Formu Düzenleyici
waveform-no-file = Dalga formu düzenleyicide yüklü dosya yok. Bir ses dosyası açın veya çok kanallı zaman çizelgesindeki bir klibe çift tıklayın.
waveform-selection-start = Başlangıç: { $time }
waveform-selection-end = Bitiş: { $time }
waveform-selection-duration = Süre: { $time }
waveform-snap-zero-crossing = Sıfır Geçişine Hizala
waveform-loop-selection = Seçimi Döngüye Al
waveform-play-selection = Seçimi Oynat
waveform-play-all = Tümünü Oynat
waveform-btn-cut = Kes
waveform-btn-copy = Kopyala
waveform-btn-paste = Yapıştır
waveform-btn-delete = Sil
waveform-btn-trim = Kırp
waveform-btn-silence = + Sessizlik
waveform-btn-reverse = Ters Çevir
waveform-btn-invert = Fazı Ters Çevir
waveform-btn-apply-to-project = Projeye Uygula
waveform-status-cut = Seçim panoya kesildi
waveform-status-copied = Seçim panoya kopyalandı
waveform-status-pasted = Panodan yapıştırıldı
waveform-status-deleted = Seçim silindi
waveform-status-trimmed = Seçime kırpıldı
waveform-status-silence-inserted = 1 saniye sessizlik eklendi
waveform-status-reversed = Ses aralığı ters çevrildi
waveform-status-phase-inverted = Ses fazı ters çevrildi
waveform-status-applied = Dalga formu değişiklikleri proje klibine uygulandı

# Aşama B: Efekt Rafı ve Ses İşlemleri
effect-btn-apply = Seçime Uygula
effect-btn-preview = Canlı Önizleme
effect-btn-bypass = Devre Dışı
effect-btn-reset = Sıfırla
effect-btn-move-up = Yukarı Taşı
effect-btn-move-down = Aşağı Taşı
effect-limiter-title = Tepe Sınırlayıcı (Limiter)
effect-delay-title = Stereo Gecikme (Delay)
effect-reverb-title = Algoritmik Yankı (Reverb)
effect-target-master = Ana Çıkış (Master)
effect-target-track = Kanal { $index }
effect-target-waveform = Dalga Biçimi Önizleme
effect-feedback = Geri Besleme
effect-mix = Kuru/Islak Karışım
effect-delay-time = Gecikme Süresi
effect-room-size = Oda Boyutu
effect-damping = Sönümleme
waveform-btn-fade-in = Giriş Sönümleme (Fade In)
waveform-btn-fade-out = Çıkış Sönümleme (Fade Out)
waveform-btn-normalize = Normalleştir...
waveform-fade-linear = Doğrusal
waveform-fade-log = Logaritmik
waveform-fade-exp = Üstel
waveform-fade-scurve = S-Eğrisi
dialog-normalize-title = Tepe Değeri Normalleştirme
dialog-normalize-target = Hedef Tepe Değeri (dBFS):
dialog-normalize-btn-apply = Uygula
status-effect-applied = Efekt ses seçimine uygulandı
status-fade-applied = Sönümleme eğrisi ses seçimine uygulandı
status-normalized = Ses tepe değeri başarıyla normalleştirildi

# Phase C: Temizleme, Onarım ve Analiz
menu-cleanup = Temizleme
menu-cleanup-capture-noise = Seçimden Gürültü Profilini Yakala
menu-cleanup-noise-reduction = Gürültü Azaltma (Spektral Geçit)...
menu-cleanup-click-remover = Çıtırtı ve Parazit Giderici...
cleanup-noise-reduction = Gürültü Azaltma
cleanup-capture-noise-profile = Gürültü Profilini Yakala
cleanup-open-noise-dialog = Gürültü Azaltma Ayarları...
cleanup-reduction-amount = Azaltma Miktarı (dB)
cleanup-sensitivity = Duyarlılık
cleanup-profile-status = Profil Durumu
cleanup-profile-captured = Yakalandı ({ $bins } bant, { $frames } kare)
cleanup-profile-none = Henüz gürültü profili yakalanmadı
cleanup-btn-capture = Seçimden Yakala
cleanup-btn-apply = Seçime Uygula
cleanup-btn-apply-all = Tüm Dosyaya Uygula
cleanup-status-applied = Gürültü azaltma uygulandı
cleanup-click-remover = Çıtırtı ve Parazit Giderici
cleanup-click-sensitivity = Duyarlılık
cleanup-click-max-width = Maksimum Çıtırtı Süresi (örnek)
cleanup-click-btn-repair = Çıtırtıları Tespit Et ve Onar
cleanup-click-result = { $count } çıtırtı/parazit onarıldı
cleanup-click-none = Seçimde çıtırtı tespit edilmedi
noise-capture-profile = Gürültü Profilini Yakala
noise-apply-selection = Gürültü Azaltma Uygula (Seçim)
noise-apply-whole = Gürültü Azaltma Uygula (Tüm Dosya)
click-remover-apply = Çıtırtı ve Parazitleri Onar

menu-analysis = Analiz
menu-analysis-loudness = Ses Yüksekliği Raporu (EBU R128)...
menu-analysis-spectrogram = Spektrogram Panelini Aç/Kapat
analysis-loudness-report = Ses Yüksekliği Raporu
analysis-loudness-title = EBU R128 Ses Yüksekliği Raporu
analysis-target-standard = Hedef Standart
analysis-integrated-lufs = Bütünleşik Ses Yüksekliği
analysis-momentary-max = Maks. Anlık
analysis-short-term-max = Maks. Kısa Süreli
analysis-loudness-range = Ses Yüksekliği Aralığı (LRA)
analysis-true-peak = Gerçek Tepe Değer (True Peak)
analysis-target-diff = Hedef Farkı
analysis-btn-reanalyze = Sesi Yeniden Analiz Et
analysis-compliant = UYUMLU
analysis-non-compliant = UYUMSUZ

spectrogram-fft-size = FFT Boyutu
spectrogram-palette = Renk Skalası
spectrogram-mode = Görüntüleme Modu
spectrogram-mode-both = Her İkisi (Bölünmüş)
spectrogram-mode-waterfall = Spektrogram (2B)
spectrogram-mode-curve = Spektrum (1B)
meter-peak = Tepe
meter-rms = RMS

# Phase D: Recording Completeness
recording-input-level = Giriş Seviyesi
recording-monitoring = Giriş İzleme (Monitoring)
recording-monitoring-enabled = Yazılımsal giriş dinleme etkinleştirildi
recording-monitoring-disabled = Yazılımsal giriş dinleme kapatıldı
recording-count-in = Geri Sayım (Count-in)
recording-count-in-off = Kapalı
recording-count-in-1bar = 1 Ölçü
recording-count-in-2bars = 2 Ölçü
recording-count-in-2s = 2 Saniye
recording-count-in-4s = 4 Saniye
recording-count-in-active = Kayıt geri sayımı devam ediyor...
recording-punch-in = Punch-In Kayıt
recording-punch-enabled = Punch-In Etkin
recording-punch-region = Punch Bölgesi
recording-punch-set-selection = Seçimden Punch Bölgesi Belirle
recording-punch-clear = Punch Bölgesini Temizle
recording-punch-preroll = Ön yürütme (Punch-in bekleniyor)...
recording-latency-compensation = Gecikme Telafisi (Latency)
recording-latency-ms = Gecikme Kayması (ms)
recording-latency-samples = { $samples } örnek
recording-device-lost = Ses giriş aygıtı bağlantısı kesildi! Kayıt güvenle saklandı.
recording-device-connected = Ses giriş aygıtı bağlandı
recording-no-device = Kayıt yapacak ses giriş aygıtı bulunamadı
recording-device-warning-title = Ses Aygıtı Bağlantısı Kesildi
recording-device-warning-msg = Ses kayıt aygıtının bağlantısı kesildi. Mevcut kayıt parçası güvenle korundu. Lütfen aygıtı yeniden bağlayın veya Tercihler'den farklı bir giriş seçin.
recording-input-routing = Giriş Yönlendirme
recording-input-mono1 = Mono (Giriş 1)
recording-input-mono2 = Mono (Giriş 2)
recording-input-stereo = Stereo (1+2)
recording-input-none = Giriş Yok

# Phase E: Multitrack Completeness (Busses, Groups, Automation, Crossfades)
mixer-busses = Alt Karışım Yolları (Submix Busses)
bus-title = Alt Karışım Yolu (Bus)
bus-add = Bus Ekle
bus-remove = Bus Kaldır
bus-output = Bus Çıkışı
bus-send = Yan Gönderim (Aux Send)
bus-send-add = Gönderim Ekle...
bus-send-pre = Fader Öncesi (Pre-Fader)
bus-send-post = Fader Sonrası (Post-Fader)
routing-master = Ana Çıkış (Master)
routing-bus = Bus: { $name }
group-title = İz Grubu
group-none = Grup Yok
group-add = Yeni Grup...
group-link-gain = Ses Düzeyini Bağla
group-link-pan = Dengeyi Bağla
group-link-mute = Sessize Almayı Bağla
group-link-solo = Soloyu Bağla
group-link-arm = Kayıt Hazırlığını Bağla
automation-lane = Otomasyon Şeridi
automation-toggle = Otomasyonu Göster/Gizle
automation-param = Parametre
automation-volume = Ses Düzeyi (dB)
automation-pan = Denge
automation-curve = Eğri
automation-curve-linear = Doğrusal (Linear)
automation-curve-bezier = Bezier (Yumuşak)
automation-curve-step = Basamaklı (Step)
automation-point-add = Kırılma noktası eklemek için tıklayın
automation-point-delete = Noktayı sil
crossfade-title = Çapraz Geçiş (Crossfade)
crossfade-equal-power = Eşit Güç (Equal-Power 3dB)
crossfade-linear = Doğrusal (Linear)
crossfade-exponential = Üstel (Exponential)

# Aşama F: İş Akışı İyileştirmeleri (İşaretçiler, Kurtarma, Kısayollar, Toplu Dışa Aktarma)
marker-title = İşaretçi
marker-add = İşaretçi Ekle
marker-add-named = Adlandırılmış İşaretçi Ekle...
marker-edit = İşaretçiyi Düzenle
marker-list = İşaretçiler...
marker-name = İşaretçi Adı
marker-frame = Çerçeve
marker-time = Zaman
marker-cd-track = CD Parça İpucu Noktası
marker-prev = Önceki İşaretçi
marker-next = Sonraki İşaretçi
marker-delete = İşaretçiyi Sil
marker-jump = İşaretçiye Atla

dialog-marker-title = İşaretçi
dialog-marker-list-title = İşaretçiler
dialog-batch-export-title = Toplu Dışa Aktarma
batch-export-stems = Kök (Stem) İzleri Dışa Aktar
batch-export-regions = İşaretçi Bölgelerini Dışa Aktar
batch-export-pattern = Dosya Adı Deseni:
batch-export-pattern-help = Belirteçler: {"{"}project{"}"}, {"{"}track{"}"}, {"{"}index{"}"}, {"{"}marker{"}"}
batch-export-output-dir = Çıkış Dizini:
batch-export-browse = Gözat...
batch-export-format = Biçim:
batch-export-bit-depth = Bit Derinliği:
batch-export-btn = Toplu Dışa Aktarmayı Başlat
batch-export-completed = Toplu dışa aktarma başarıyla tamamlandı

dialog-keybindings-title = Klavye Kısayolları
keybindings-filter = Kısayolları ara:
keybindings-action = Eylem
keybindings-shortcut = Kısayol
keybindings-conflicts-warning = Çakışma algılandı: birden çok eylem aynı kısayolu paylaşıyor!
keybindings-reset = Varsayılanlara Sıfırla
keybindings-export = JSON Olarak Dışa Aktar...
keybindings-import = JSON İçe Aktar...

dialog-recovery-title = Oturum Çökme Kurtarma
recovery-prompt = Kaydedilmemiş bir proje oturumu bulundu ({ $time }). Kurtarmak ister misiniz?
recovery-restore = Oturumu Kurtar
recovery-discard = Yoksay ve Sil
recovery-restored = Proje oturumu çökme kaydından kurtarıldı
recovery-discarded = Çökme kurtarma kaydı silindi

# v0.2.0 Özellikleri
snap-grid-label = Hizala
snap-off = Kapalı
snap-seconds = 1 sn
snap-half-second = 0.5 sn
snap-beats = Vuruş
snap-bars = Ölçü
metronome-toggle = Metronom
auto-crossfade-toggle = Oto Geçiş
drop-audio-hint = İçe aktarmak için ses dosyalarını bir ize bırakın

menu-new-from-template = Şablondan Yeni Proje
template-empty = Boş Proje
template-podcast-two-hosts = 2 Kişilik Podcast
template-vocal-backing = Vokal + Altyapı
template-audio-restoration = Ses Temizleme

edit-selection-submenu = Zaman Seçimi
action-ripple-delete-selection = Seçimi Kaydırarak Sil (Ripple)
action-silence-selection = Seçimi Sustur
action-split-at-selection = Seçim Sınırlarından Böl
action-export-selection = Seçimi Dışa Aktar...

effect-noise-gate = Gürültü Kapısı (Gate)
effect-deesser = De-Esser (Sibilans)
effect-hold = Tutma (ms)
effect-range = Aralık (dB)
effect-presets-label = Hazır Zincir:
effect-preset-select = Şablon Seç...
effect-preset-podcast-vocal = Podcast Vokal
effect-preset-warm-radio = Sıcak Radyo
effect-preset-clean-speech = Temiz Konuşma

export-mp3-bitrate = MP3 Bit Hızı:
export-ogg-quality = OGG Kalitesi:
export-lufs-streaming = -14 LUFS (Yayın)
export-lufs-podcast = -16 LUFS (Podcast)
export-lufs-ebu = -23 LUFS (EBU R128)
export-chapter-markers = Bölüm İşaretçilerini Dışa Aktar (.txt)
export-chapters-completed = Bölüm işaretçileri dışa aktarıldı

timeline-tracks-header = İzler ({ $count })
timeline-add-track = + İz Ekle
timeline-add-track-tooltip = Yeni ses izi ekle
timeline-track-default-name = İz { $index }
effect-btn-reset-tooltip = Parametreleri varsayılana sıfırla
effect-eq-freq-short = Frek:
effect-eq-gain-short = Kazanç (dB):
dialog-loudness-no-data = Analiz verisi yok. Ölçmek için Yeniden Analiz Et'e tıklayın.
dialog-btn-save = Kaydet
dialog-marker-default-label = İşaretçi
nr-capture-profile-tooltip = Mevcut dalga formu seçiminden gürültü profilini yakala
waveform-back-multitrack-tooltip = Çok kanallı zaman çizelgesine dön (Tuş: 1)
waveform-undo-tooltip = Geri Al (Ctrl+Z)
waveform-redo-tooltip = Yinele (Ctrl+Y)
waveform-cut-tooltip = Seçimi panoya kes (Ctrl+X)
waveform-copy-tooltip = Seçimi panoya kopyala (Ctrl+C)
waveform-paste-tooltip = Panodan yapıştır (Ctrl+V)
waveform-delete-tooltip = Seçimi sil (Delete)
waveform-trim-tooltip = Seçime kırp (Ctrl+T)
waveform-silence-tooltip = İmlece veya seçime 1 saniye sessizlik ekle (Ctrl+I)
waveform-reverse-tooltip = Seçili aralığı veya tüm dosyayı ters çevir
waveform-invert-tooltip = Seçili aralığın veya tüm dosyanın fazını ters çevir
waveform-normalize-tooltip = Ses aralığını hedef dBFS seviyesine normalize et
waveform-effects-tooltip = Canlı önizlemeli Efekt Rafını aç
waveform-click-remover-tooltip = Çıtırtı & Patlama Gidericiyi aç
waveform-loudness-tooltip = EBU R128 Ses Yüksekliği Raporunu aç
waveform-zero-crossing-tooltip = Seçim sınırlarını en yakın sıfır geçişine otomatik hizala
waveform-loop-sel-tooltip = Aktif zaman seçimi içinde döngü oynat
waveform-apply-project-tooltip = Düzenlenen dalga formunu proje klibine kaydet
waveform-clear-sel-tooltip = Seçimi temizle
waveform-zoom-out-tooltip = Uzaklaştır (Ctrl+Eksi)
waveform-zoom-in-tooltip = Yakınlaştır (Ctrl+Artı)
waveform-zoom-reset-tooltip = Yakınlaştırmayı Sıfırla

# Geçmiş Paneli
history-panel-title = Düzenleme Geçmişi
history-undo-stack = Geri Alınabilirler
history-redo-stack = Yinelenecekler
history-empty = Henüz kayıtlı düzenleme yok.

# Sağ Tık Menüleri
ctx-open-in-waveform = Dalga Formu Düzenleyicide Aç
ctx-split-at-playhead = İmleç Konumundan Böl
ctx-split-at-selection = Seçim Sınırlarından Böl
ctx-duplicate-clip = Klibi Çoğalt
ctx-silence-selection = Seçimi Sessizleştir
ctx-ripple-delete = Kaydırarak Sil (Ripple Delete)
ctx-fade-in = Giriş Sönümü (Fade In)
ctx-fade-out = Çıkış Sönümü (Fade Out)
ctx-fade-clear = Fade'i Sıfırla
ctx-separate-stems = Stem Ayırma...
ctx-add-track = Kanal Ekle
ctx-drop-marker = İşaretçi Ekle
ctx-normalize = Normalize Et
ctx-restoration = Ses Onarım ve Restorasyon
ctx-dehum-50 = Uğultu Gider (50 Hz)
ctx-dehum-60 = Uğultu Gider (60 Hz)
ctx-declip = Kırpılma Onar (De-Clip)
ctx-dereverb = Yankı Azalt (De-Reverb)
ctx-apply-effects = Aktif Efektleri Uygula
ctx-loudness-report = Ses Yüksekliği Raporu

# Eklenti ve Demucs Durumu
plugin-passthrough-notice = Not: VST3/LV2 desteği şu an önizleme aşamasındadır (yalnızca tarama ve slot kaydı; ses işleme passthrough).
demucs-copy-cmd = Kurulum Komutunu Kopyala
demucs-recheck = Tekrar Kontrol Et
decode-too-large = Ses dosyası bellek sınırını ({ $mb } MB) aşıyor.
project-newer-schema-error = Bu proje daha yeni bir steM sürümüyle kaydedilmiş (şema v{ $version }). Açmak için lütfen steM'i güncelleyin.
recording-write-error = Kayıt disk yazma hatası: ses kaydı kesilmiş olabilir.
recording-orphaned-found = { $dir } dizininde yarım kalmış kayıt dosyası bulundu.
plugin-slot-passthrough-warning = Eklenti şu an ses işlemiyor (yalnızca kayıt/yer tutucu).

# Karşılama Ekranı ve Şablonlar
menu-welcome-screen = Karşılama Ekranı
template-voiceover = Seslendirme (Voiceover)
template-music-production = Müzik Prodüksiyonu
welcome-title = Stüdyonuz burada başlar.
welcome-subtitle = Saf Rust ile tahribatsız çok kanallı kayıt, hassas ses kurgusu ve mastering.
welcome-action-new = Yeni Proje
welcome-action-open = Mevcut Projeyi Aç
welcome-action-import = Ses İçe Aktar
welcome-templates-heading = Proje Şablonları
welcome-templates-subheading = Kalibre edilmiş kanal yönlendirmesi ve hazır efekt zincirleriyle hemen başlayın.
welcome-tpl-empty-badge = 1 KANAL • TEMİZ BAŞLANGIÇ
welcome-tpl-empty-desc = Ön tanımlı efekt içermeyen tek stereo-hazır ses izi.
welcome-tpl-podcast-badge = 3 KANAL • DİYALOG FX
welcome-tpl-podcast-desc = Gate, de-esser ve arka plan müzik izi içeren sunucu & konuk kurulumu.
welcome-tpl-voiceover-badge = 1 KANAL • YAYIN HAZIR
welcome-tpl-voiceover-desc = Gate, de-esser, kompresör ve limiter ile kayda hazır tek vokal izi.
welcome-tpl-music-badge = 4 KANAL • MİKS HAZIR
welcome-tpl-music-desc = Davul, bas, enstrümanlar ve reverb'lü ana vokal kanalları.
welcome-recent-heading = Son Projeler
welcome-recent-clear = Temizle
welcome-recent-empty-title = Henüz son proje yok
welcome-recent-empty-desc = Açtığınız veya kaydettiğiniz projeler hızlı erişim için burada listelenir.
welcome-recent-missing-badge = Bulunamadı
welcome-recent-missing = Proje dosyası bulunamadı veya erişilemiyor: { $path }
welcome-recent-remove = Son projeler listesinden kaldır
welcome-studio-heading = Stüdyo Bilgisi
welcome-studio-engine-ready = Ses Motoru Hazır
welcome-studio-engine-unavailable = Ses Motoru Kullanılamıyor
welcome-studio-output = Çıkış
welcome-studio-input = Giriş
menu-file-collect-all-save = Tümünü Topla ve Kaydet...
status-collect-saved = Proje toplandı ve kaydedildi ({ $count } dosya kopyalandı).
action-strip-silence = Sessizliği Temizle (Strip Silence)
status-strip-silence-none = Eşik değerine uyan sessiz bölge bulunamadı.
status-strip-silence-done = { $count } sessiz bölge temizlendi.
welcome-recent-search-placeholder = Son projelerde ara...
welcome-recent-pin = Projeyi sabitle
welcome-recent-unpin = Sabitlemeyi kaldır
welcome-recent-no-match = Eşleşen son proje bulunamadı.







