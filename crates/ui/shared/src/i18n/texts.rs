/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.434990
+ Revised: 	2026/12/22 14:29:15.055298
*/

//! Every text with its English and Spanish wording, one entry each.

texts! {
    AppName => "BurnWarden", "BurnWarden";
    AppDescription => "Shows how much of your Claude plan you've used: the session, the week, each model, and your extra-usage credits.",
        "Muestra cuánto has usado de tu plan de Claude: la sesión, la semana, cada modelo y tus créditos de uso adicional.";

    // Shell
    NavMeter => "Usage", "Uso";
    NavSettings => "Settings", "Ajustes";
    PinOnTop => "Keep the window above other windows", "Mantener la ventana por encima de las demás";
    UnpinOnTop => "Stop keeping the window above other windows", "Dejar de mantener la ventana por encima de las demás";
    CloseWindow => "Close", "Cerrar";
    NavCredits => "Credits", "Créditos";
    NavResets => "Resets", "Reinicios";
    NavActivity => "Activity", "Actividad";
    SettingsGeneral => "General", "General";
    HideToTray => "Hide to tray — keeps running; open it again from the tray icon",
        "Ocultar en la bandeja: sigue funcionando; vuelve a abrirla desde el icono de la bandeja";
    NoTray => "This desktop has no tray, so the window can't be hidden.",
        "Este escritorio no tiene bandeja, así que la ventana no se puede ocultar.";
    Dismiss => "Dismiss", "Cerrar";
    SettingsNotSaved => "Couldn't save the settings.", "No se han podido guardar los ajustes.";
    SettingsDamaged => "The settings file was damaged, so the defaults are in use.",
        "El archivo de ajustes estaba dañado, así que se usan los valores por defecto.";
    StartFailed => "BurnWarden couldn't start. Its log has the details: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden no ha podido arrancar. Su registro tiene los detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs";
    WindowFailed => "BurnWarden couldn't open its window; it stays in the tray. Its log has the details: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden no ha podido abrir su ventana; sigue en la bandeja. Su registro tiene los detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs";
    NoHomeFolder => "BurnWarden couldn't find your user folders, so it can't start. Sign in to Windows with your own account and try again.",
        "BurnWarden no ha encontrado tus carpetas de usuario, así que no puede arrancar. Inicia sesión en Windows con tu propia cuenta y vuelve a intentarlo.";
    RelaunchFailed => "BurnWarden was updated, but the new version couldn't be started. Start BurnWarden again.",
        "BurnWarden se ha actualizado, pero la versión nueva no ha podido arrancar. Vuelve a abrir BurnWarden.";
    SetupStartFailed => "BurnWarden's update wasn't installed: its installer couldn't be started. Start BurnWarden again to go on with this version.",
        "No se ha instalado la actualización de BurnWarden: su instalador no ha podido arrancar. Vuelve a abrir BurnWarden para seguir con esta versión.";
    NotAnswering => "BurnWarden is already running, but didn't answer. Quit it from its tray icon or Task Manager, then start it again.",
        "BurnWarden ya está en marcha, pero no ha respondido. Ciérralo desde su icono de la bandeja o el Administrador de tareas y vuelve a abrirlo.";
    LogsUnavailable => "BurnWarden couldn't open its log file, so this run keeps no log. Check that your user folder isn't full or read-only.",
        "BurnWarden no ha podido abrir su archivo de registro, así que esta vez no guarda registro. Revisa que tu carpeta de usuario no esté llena ni sea de solo lectura.";
    SettingsUnreadable => "The settings file couldn't be read, so the defaults are in use and your changes won't be saved until BurnWarden restarts.",
        "No se ha podido leer el archivo de ajustes, así que se usan los valores por defecto y tus cambios no se guardarán hasta que BurnWarden se reinicie.";

    // Tray
    TrayOpen => "Open {}", "Abrir {}";
    TrayRefresh => "Refresh now", "Actualizar ahora";
    TrayQuit => "Quit", "Salir";
    TraySummary => "Session {} · Week {}", "Sesión {} · Semana {}";

    // Meter
    GaugeSession => "Session", "Sesión";
    GaugeWeekly => "Week", "Semana";
    GaugeWeeklyModel => "{} week", "Semana {}";
    NotStarted => "Starts when used", "Empieza al usarse";
    ShareOther => "Other", "Otros";
    UsedWord => "used", "usado";
    LockedSession => "Session used up", "Sesión agotada";
    LockedWeek => "Week used up", "Semana agotada";
    LockedOnCredits => "Using extra-usage credits: {}", "Usando créditos de uso adicional: {}";
    BackAt => "Back at {}", "Vuelves a las {}";
    BackOn => "Back on {}", "Vuelves el {}";
    DurationLive => "{} d {}", "{} d {}";
    PaceRunsOutIn => "Runs out in {}", "Se agota en {}";
    // Spanish says no "quedan": the longer words wouldn't leave room for the seconds.
    PromoLeft => "{}× usage · {} left", "Uso {}× · {}";
    PromoNoMultipleLeft => "Usage promotion · {} left", "Promoción de uso · {}";
    ResetsIn => "Resets in {}", "Reinicio en {}";
    ResetsSoon => "Resets any moment", "Se reinicia en cualquier momento";
    CreditsTitle => "Extra-usage credits", "Créditos de uso adicional";
    CreditsUsed => "{} of {} this month", "{} de {} este mes";
    CreditsUsedNoCap => "{} used this month", "{} usados este mes";
    CreditsOn => "On: used when you reach a plan limit", "Activados: se usan al llegar a un límite del plan";
    CreditsOff => "Off", "Desactivados";
    CreditsOffReason => "Off ({})", "Desactivados ({})";
    CreditsReasonOutOfCredits => "no credits left", "no quedan créditos";
    ResetsTitle => "Limit resets", "Reinicios de límite";
    ResetsLeft => "{} of {} left", "Quedan {} de {}";
    ResetsLeftOne => "1 of {} left", "Queda 1 de {}";
    ResetExpired => "Expired on {}", "Vencido el {}";
    ResetUsed => "Used", "Usado";
    ResetUseBy => "Use by {}", "Úsalo antes del {}";
    ResetUseNow => "Use reset", "Usar reinicio";
    ResetOffer => "Free reset available: {}", "Tienes un reinicio gratis: {}";
    ResetConfirm => "Use this reset now? It can't be undone.", "¿Usar este reinicio ahora? No se puede deshacer.";
    ResetConfirmYes => "Use it", "Usarlo";
    ResetConfirmNo => "Not now", "Ahora no";
    ResetUsing => "Using the reset…", "Usando el reinicio…";
    ResetChecking => "Checking whether the reset was used…", "Comprobando si se usó el reinicio…";
    ResetDone => "Reset used.", "Reinicio usado.";
    ResetRefused => "The reset wasn't used: {}", "No se usó el reinicio: {}";
    ResetUnconfirmed => "It isn't known whether the reset was used; Resets shows how many are left.",
        "No se sabe si se usó el reinicio; Reinicios muestra cuántos quedan.";
    ReasonResetNotNext => "the service takes its resets in another order", "el servicio usa sus reinicios en otro orden";
    ReasonResetGone => "it is no longer available", "ya no está disponible";
    ReasonResetOther => "the service refused it", "el servicio lo rechazó";
    ReasonResetNotUnderstood => "the service didn't understand BurnWarden's request; an update should fix it",
        "el servicio no entendió la petición de BurnWarden; una actualización debería arreglarlo";
    ApiCreditsTitle => "API credits", "Créditos de API";
    ApiLinked => "Linked {}", "Vinculada el {}";
    ApiBalance => "{} in credits", "{} en créditos";
    BreakdownTitle => "This week by where you used Claude", "Esta semana según dónde usaste Claude";
    PlanNameFree => "Free", "Gratuito";
    NoCredits => "No extra-usage credits or linked API organisation yet.",
        "Aún no hay créditos de uso adicional ni organización de API vinculada.";
    NoResets => "Your plan has no limit resets right now.", "Tu plan no tiene reinicios de límite ahora mismo.";
    NoActivity => "Nothing used this week yet.", "Aún no se ha usado nada esta semana.";
    RefreshNow => "Refresh now", "Actualizar ahora";
    NoLimits => "Your plan reports no limits right now.", "Tu plan no informa de límites ahora mismo.";
    Refreshing => "Refreshing…", "Actualizando…";
    UpdatedAt => "Updated {}", "Actualizado a las {}";
    UpdatedOn => "Updated {}", "Actualizado el {}";
    NextTryAt => "next try {}", "reintento a las {}";
    NoFigures => "No figures yet.", "Aún no hay datos.";
    WaitingForFirst => "Asking for your usage…", "Pidiendo tu uso…";
    ProblemSignedOut => "Claude Code isn't signed in on this computer. Sign in to Claude Code, then press Refresh now.",
        "Claude Code no tiene sesión iniciada en este ordenador. Inicia sesión en Claude Code y pulsa Actualizar ahora.";
    ProblemSignInExpired => "Claude Code's sign-in has expired. Open Claude Code to renew it; BurnWarden picks it up by itself.",
        "La sesión de Claude Code ha caducado. Abre Claude Code para renovarla; BurnWarden la recoge solo.";
    ProblemSignInRefused => "Claude Code's sign-in isn't allowed to read usage. Sign in again in Claude Code with /login; BurnWarden picks it up by itself.",
        "La sesión de Claude Code no tiene permiso para leer el uso. Vuelve a iniciar sesión en Claude Code con /login; BurnWarden la recoge solo.";
    ProblemSignInUnreadable => "BurnWarden couldn't read Claude Code's sign-in file. Check that Claude Code is installed and signed in.",
        "BurnWarden no ha podido leer el archivo de inicio de sesión de Claude Code. Revisa que Claude Code esté instalado y con sesión iniciada.";
    ProblemRateLimited => "The usage service asked to slow down. BurnWarden will try again later.",
        "El servicio de uso pidió ir más despacio. BurnWarden lo volverá a intentar más tarde.";
    ProblemUnreachable => "The usage service couldn't be reached ({}). Check the connection; BurnWarden keeps trying.",
        "No se ha podido contactar con el servicio de uso ({}). Revisa la conexión; BurnWarden sigue intentándolo.";
    ProblemUnreadable => "The usage service answered in a way this version doesn't understand. Check for an update in Settings.",
        "El servicio de uso respondió de una forma que esta versión no entiende. Busca una actualización en Ajustes.";
    DayAndTime => "{} at {}", "{} a las {}";

    // Settings
    RefreshEvery => "Refresh every (minutes)", "Actualizar cada (minutos)";
    AlwaysOnTop => "Keep the window above other windows", "Mantener la ventana por encima de las demás";
    ShowBreakdown => "Show where the week's usage went", "Mostrar en qué se usó la semana";
    Theme => "Theme", "Tema";
    ThemeSystem => "System", "Sistema";
    ThemeLight => "Light", "Claro";
    ThemeDark => "Dark", "Oscuro";
    SectionLanguage => "Language", "Idioma";
    LanguageSystem => "System", "Sistema";
    LanguageEnglish => "English", "English";
    LanguageSpanish => "Español", "Español";
    CloseToTray => "Keep running in the tray when I close the window", "Seguir en la bandeja al cerrar la ventana";
    StartAtLogonTray => "Start at logon (in the tray)", "Iniciar al entrar en el sistema (en la bandeja)";
    StartAtLogon => "Start at logon", "Iniciar al entrar en el sistema";
    LogonFailed => "Could not change start at logon. The system didn't allow it.",
        "No se pudo cambiar el inicio al entrar en el sistema. El sistema no lo permitió.";
    SectionUpdates => "Updates", "Actualizaciones";
    SectionAbout => "About", "Acerca de";

    // About
    Author => "Author: {}", "Autor: {}";
    BackToUsage => "Back to your usage", "Volver a tu uso";
    PublishedBy => "Published by", "Publicada por";
    License => "Licence:", "Licencia:";
    ReadLicence => "Read the licence", "Leer la licencia";
    HideLicence => "Hide the licence", "Ocultar la licencia";
    ThirdPartyLicences => "Third-party licences", "Licencias de terceros";
    BackToAbout => "Back to About", "Volver a Acerca de";
    NotAffiliated => "Unofficial: not made or endorsed by Anthropic, whose usage service may change. Claude is its trademark.",
        "No oficial: ni hecha ni respaldada por Anthropic, cuyo servicio de uso puede cambiar. Claude es una marca suya.";
    SourceCode => "Source code", "Código fuente";
    Changelog => "Changelog", "Cambios";
    ReportProblem => "Report a problem", "Informar de un problema";
    Releases => "Releases", "Versiones";
    BuildFromSource => "Built from source", "Compilada desde el código fuente";

    // Updates
    UpdateVersion => "Version {} · {}", "Versión {} · {}";
    UpdateReleaseBuild => "{} release", "versión publicada para {}";
    UpdateSourceBuild => "This copy was built from source. Update it with git pull and a new build.",
        "Esta copia se compiló desde el código fuente. Actualízala con git pull y una compilación nueva.";
    UpdateCheckAutomatically => "Check for updates automatically", "Buscar actualizaciones automáticamente";
    UpdateCheckNow => "Check now", "Buscar ahora";
    UpdateChecking => "Checking for updates…", "Buscando actualizaciones…";
    UpdateNotChecked => "Not checked yet.", "Aún no se ha comprobado.";
    UpdateLastChecked => "Last checked {}.", "Última comprobación: {}.";
    UpdateUpToDate => "BurnWarden is up to date (checked {}).", "BurnWarden está al día (comprobado {}).";
    UpdateAvailableLine => "BurnWarden {} is available (checked {}).", "BurnWarden {} está disponible (comprobado {}).";
    UpdateSkippedLine => "BurnWarden {} is available; you chose to skip it (checked {}).",
        "BurnWarden {} está disponible; elegiste saltártela (comprobado {}).";
    CheckedAt => "at {}", "a las {}";
    CheckedOn => "on {}", "el {}";
    CheckedNever => "never", "nunca";
    UpdateNoBuild => "BurnWarden {} is out, but has no build for this system yet.",
        "Ha salido BurnWarden {}, pero aún no hay versión para este sistema.";
    UpdateCheckFailed => "Couldn't check for updates: {}", "No se ha podido buscar actualizaciones: {}";
    UpdateBanner => "BurnWarden {} is available.", "BurnWarden {} está disponible.";
    UpdateAndRestart => "Update and restart", "Actualizar y reiniciar";
    UpdateSkip => "Skip this version", "Saltar esta versión";
    UpdateStopSkipping => "Stop skipping {}", "Dejar de saltar la versión {}";
    UpdateCancel => "Cancel", "Cancelar";
    UpdateDownloadingPercent => "Downloading BurnWarden {}… {}%", "Descargando BurnWarden {}… {} %";
    UpdateDownloadingSize => "Downloading BurnWarden {}… {} MiB", "Descargando BurnWarden {}… {} MiB";
    UpdateInstalledRestarting => "BurnWarden {} is installed. Restarting…", "BurnWarden {} está instalada. Reiniciando…";
    UpdateInstalling => "Installing BurnWarden {}…", "Instalando BurnWarden {}…";
    UpdateChecksumRefused => "The download of BurnWarden {} didn't match its checksum, so it wasn't installed.",
        "La descarga de BurnWarden {} no coincidía con su suma de comprobación, así que no se ha instalado.";
    UpdateSignatureRefused => "The download of BurnWarden {} isn't signed with BurnWarden's release key, so it wasn't installed.",
        "La descarga de BurnWarden {} no está firmada con la clave de publicación de BurnWarden, así que no se ha instalado.";
    UpdateDownloadFailed => "BurnWarden {} couldn't be downloaded: {}. Try again, or download it from {}",
        "No se ha podido descargar BurnWarden {}: {}. Vuelve a intentarlo o descárgala desde {}";
    UpdateReplaceFailed => "BurnWarden couldn't replace itself at {}: {}. Download it from the release page instead: {}",
        "BurnWarden no ha podido sustituirse en {}: {}. Descárgala desde la página de la versión: {}";
    UpdateSetupFailed => "BurnWarden {} couldn't be installed: its installer stopped before it finished (its log: {}). Download it from the release page instead: {}",
        "No se ha podido instalar BurnWarden {}: su instalador se detuvo antes de terminar (su registro: {}). Descárgala desde la página de la versión: {}";
    ReasonTimeout => "the request timed out", "la petición tardó demasiado";
    ReasonHostNotFound => "the server couldn't be found", "no se ha encontrado el servidor";
    ReasonConnectionFailed => "the connection failed", "la conexión ha fallado";
    ReasonTooLarge => "the answer was too large", "la respuesta era demasiado grande";
    ReasonNotHttps => "the server didn't use HTTPS", "el servidor no usaba HTTPS";
    ReasonTls => "the secure connection failed", "la conexión segura ha fallado";
    ReasonStatus => "the server answered {}", "el servidor respondió {}";
    ReasonUnreadable => "the answer wasn't readable", "la respuesta no se podía leer";
    ReasonCrashed => "the check stopped unexpectedly", "la comprobación se detuvo inesperadamente";
    ReasonStalled => "the download stalled", "la descarga se quedó parada";
    ReasonInterrupted => "the download stopped unexpectedly", "la descarga se detuvo de forma inesperada";
    ReasonTookTooLong => "the download took too long", "la descarga tardó demasiado";
    ReasonTruncated => "the download didn't arrive whole", "la descarga no llegó completa";
    ReasonDisk => "it couldn't be saved", "no se ha podido guardar";
    ReasonReplace => "the old program couldn't be replaced", "no se ha podido sustituir el programa anterior";
    ReasonCancelled => "the update was cancelled", "se canceló la actualización";
    ReasonNoPermission => "administrator permission wasn't given", "no se ha dado permiso de administrador";
    ReasonHelperUnsigned => "its signature isn't from a release key", "su firma no es de una clave de publicación";
    ReasonHelperWrongStatement => "its signature is for another file or version", "su firma es de otro archivo o versión";
    ReasonHelperNotNewer => "it isn't newer than this copy", "no es más reciente que esta copia";
    ReasonHelperChecksum => "the copy beside the program doesn't match the download", "la copia junto al programa no coincide con la descarga";

    // Durations
    DurationDaysHours => "{} d {} h", "{} d {} h";
    DurationHoursMinutes => "{} h {} min", "{} h {} min";
    DurationMinutes => "{} min", "{} min";
    UnitDays => "{}d", "{}d";
    UnitHours => "{}h", "{}h";
    UnitMinutes => "{}m", "{}m";
    UnitSeconds => "{}s", "{}s";
}
