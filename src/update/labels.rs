//! Localized messages shared by the installation and update workers.
use crate::i18n::tr;

#[derive(Clone, Copy)]
pub(crate) struct Label(&'static str, &'static str);

impl Label {
    pub(crate) fn with(self, value: &str) -> String {
        tr(self.0, self.1).replace("{}", value)
    }
}

impl From<Label> for String {
    fn from(label: Label) -> Self {
        tr(label.0, label.1).to_owned()
    }
}

macro_rules! labels {
    ($($name:ident: $english:literal, $dutch:literal;)+) => {
        $(pub(crate) const $name: Label = Label($english, $dutch);)+
        #[test]
        fn both_languages_preserve_the_same_values() {
            for label in [$($name),+] {
                assert!(!label.0.trim().is_empty() && !label.1.trim().is_empty());
                assert_eq!(label.0.matches("{}").count(), label.1.matches("{}").count());
            }
        }
    };
}

labels! {
    CANCEL: "Tool installation canceled.",
        "Installatie van de hulpmiddelen geannuleerd.";
    DISK: "Could not save the file. Check free space and write permissions in the installation folder.",
        "Opslaan mislukt. Controleer de vrije ruimte en schrijfrechten in de programmamap.";
    UNSAFE: "Unsafe path in the installation folder. Reinstall VideoHaler.",
        "Onveilig pad in de programmamap. Installeer VideoHaler opnieuw.";
    ARCHIVE: "The ZIP file is incomplete or contains an unsafe path.",
        "Het ZIP-bestand is onvolledig of bevat een onveilig pad.";
    CONFIG: "The built-in list of tools is invalid. Reinstall VideoHaler.",
        "De ingebouwde lijst met hulpmiddelen klopt niet. Installeer VideoHaler opnieuw.";
    TOO_SLOW: "This is taking too long. Try again or use a local folder.",
        "Het ophalen duurt te lang. Probeer opnieuw of gebruik een lokale map.";
    READ_FAILED: "Could not read {}. Try again.",
        "Kan {} niet lezen. Probeer opnieuw.";
    TOO_LARGE: "The file {} is too large.",
        "Het bestand {} is te groot.";
    MISSING_FILE: "The selected folder does not contain a valid copy of {}.",
        "In de gekozen map ontbreekt een geldig bestand {}.";
    READING: "Reading · {}", "Inlezen · {}";
    CONNECTING: "Connecting to GitHub · {}", "Verbinden met GitHub · {}";
    SECURE_CONNECTION: "Could not establish a secure connection.",
        "Kan geen beveiligde verbinding instellen.";
    UNREACHABLE: "Could not reach GitHub to download {}. Try again later.",
        "GitHub is niet bereikbaar voor {}. Probeer later opnieuw.";
    BAD_DOWNLOAD: "GitHub did not return a valid download for {}.",
        "GitHub gaf geen geldige download voor {}.";
    DOWNLOADING: "Downloading · {}", "Ophalen · {}";
    HASH_MISMATCH: "The SHA-256 checksum for {} does not match. Use the original release.",
        "De SHA-256 van {} klopt niet. Gebruik de originele uitgave.";
    EXTRACTING: "Extracting · {}", "Uitpakken · {}";
    EXTRACTED_HASH: "The SHA-256 checksum for {} does not match after extraction.",
        "De SHA-256 van {} klopt na uitpakken niet.";
    CHECKING: "Checking · {}", "Controleren · {}";
    SIGNATURE_CHECK: "Verifying the yt-dlp OpenPGP signature",
        "OpenPGP-handtekening van yt-dlp controleren";
    PLACE_FAILED: "Could not install {}. Stop active downloads and try again.",
        "Kan {} niet plaatsen. Sluit actieve taken en probeer opnieuw.";

    STORAGE: "Cannot safely write to the update folder. Check free space and permissions.",
        "Kan de lokale updatemap niet veilig bijwerken. Controleer ruimte en rechten.";
    INVALID: "The update was rejected because it is invalid or older than the active version.",
        "Ongeldige of oudere update geweigerd.";
    DAMAGED_STATE: "Local update data is damaged. The original version is active.",
        "Lokale updategegevens zijn beschadigd. De basisversie is actief.";
    BASE_ACTIVE: "The original version of yt-dlp is active.",
        "De basisversie van yt-dlp is actief.";
    INCOMPLETE: "Skipped an incomplete update. The current version remains active.",
        "Onvolledige update overgeslagen. De huidige versie blijft actief.";
    MISSING_ENGINE: "yt-dlp is missing. Go to Settings → Maintenance → Repair tools.",
        "yt-dlp ontbreekt. Kies Instellingen → Onderhoud → Hulpmiddelen herstellen.";
    ENGINE_CHANGED: "The yt-dlp version changed after verification.",
        "De versie van yt-dlp is na de controle veranderd.";
    UP_TO_DATE: "No newer version of yt-dlp is available.",
        "Er is geen nieuwere downloadengine beschikbaar.";
    BLOCKED: "The restored version will stay active until a newer update is available.",
        "De teruggezette versie blijft actief tot een nieuwere update verschijnt.";
    STAGED: "Update verified. It will take effect when the queue is empty.",
        "Update gecontroleerd. De wissel volgt zodra de wachtrij vrij is.";
    ACTIVE: "yt-dlp {} is active.", "yt-dlp {} is actief.";
    NO_PREVIOUS: "No previous version is available.",
        "Er is geen eerdere versie beschikbaar.";
    RESTORED: "Restored yt-dlp {}.", "yt-dlp {} is hersteld.";

    NETWORK: "Cannot reach GitHub. Check again later.",
        "GitHub is niet bereikbaar. Controleer later opnieuw.";
    INVALID_RELEASE: "GitHub did not return a valid stable release for Windows.",
        "GitHub gaf geen geldige, stabiele Windows-versie terug.";
    GITHUB_LIMIT: "GitHub is temporarily limiting requests. Try again later.",
        "GitHub weigert tijdelijk nieuwe aanvragen. Probeer het later.";
    FAIL: "This version of yt-dlp is incompatible with VideoHaler.",
        "Deze versie van yt-dlp werkt niet met VideoHaler.";
    NO_WRITE: "Cannot write to the update folder.",
        "Geen schrijfrechten in de updatemap.";
    VERSION_MISMATCH: "The version reported by yt-dlp differs from the verified release.",
        "yt-dlp meldt een ander versienummer dan de gecontroleerde release.";
    BAD_KEY: "The trusted yt-dlp signing key is invalid.",
        "De vaste ondertekeningssleutel van yt-dlp is ongeldig.";
    BAD_SIG: "The OpenPGP signature for this update is invalid.",
        "De OpenPGP-handtekening van de update is ongeldig.";
    BAD_LIST: "The signed list must contain exactly one SHA-256 checksum for yt-dlp.exe.",
        "In de ondertekende lijst ontbreekt een unieke SHA-256 voor yt-dlp.exe.";
    BAD_EXE: "The checksum for yt-dlp.exe does not match.",
        "De controlesom van yt-dlp.exe klopt niet.";
    REPAIR: "yt-dlp is missing or damaged. Go to Settings → Maintenance → Repair tools.",
        "yt-dlp ontbreekt of is beschadigd. Kies Instellingen → Onderhoud → Hulpmiddelen herstellen.";
    WRONG_PLATFORM: "The signed download is not a Windows x64 application.",
        "De ondertekende download is geen Windows x64-programma.";
}
