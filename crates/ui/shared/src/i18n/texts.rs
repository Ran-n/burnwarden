/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.434990
+ Revised: 	2026/12/20 00:23:22.333462
*/

//! Every text with its English and Spanish wording, one entry each.

texts! {
    AppName => "Burnwarden", "Burnwarden";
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
    StartFailed => "Burnwarden couldn't start. Its log has the details: %APPDATA%\\Breren\\Burnwarden\\data\\logs",
        "Burnwarden no ha podido arrancar. Su registro tiene los detalles: %APPDATA%\\Breren\\Burnwarden\\data\\logs";
    WindowFailed => "Burnwarden couldn't open its window; it stays in the tray. Its log has the details: %APPDATA%\\Breren\\Burnwarden\\data\\logs",
        "Burnwarden no ha podido abrir su ventana; sigue en la bandeja. Su registro tiene los detalles: %APPDATA%\\Breren\\Burnwarden\\data\\logs";
    NoHomeFolder => "Burnwarden couldn't find your user folders, so it can't start. Sign in to Windows with your own account and try again.",
        "Burnwarden no ha encontrado tus carpetas de usuario, así que no puede arrancar. Inicia sesión en Windows con tu propia cuenta y vuelve a intentarlo.";
    RelaunchFailed => "Burnwarden was updated, but the new version couldn't be started. Start Burnwarden again.",
        "Burnwarden se ha actualizado, pero la versión nueva no ha podido arrancar. Vuelve a abrir Burnwarden.";
    NotAnswering => "Burnwarden is already running, but didn't answer. Quit it from its tray icon or Task Manager, then start it again.",
        "Burnwarden ya está en marcha, pero no ha respondido. Ciérralo desde su icono de la bandeja o el Administrador de tareas y vuelve a abrirlo.";
    LogsUnavailable => "Burnwarden couldn't open its log file, so this run keeps no log. Check that your user folder isn't full or read-only.",
        "Burnwarden no ha podido abrir su archivo de registro, así que esta vez no guarda registro. Revisa que tu carpeta de usuario no esté llena ni sea de solo lectura.";
    SettingsUnreadable => "The settings file couldn't be read, so the defaults are in use and your changes won't be saved until Burnwarden restarts.",
        "No se ha podido leer el archivo de ajustes, así que se usan los valores por defecto y tus cambios no se guardarán hasta que Burnwarden se reinicie.";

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
    PaceRunsOutIn => "Runs out in {}", "Se agota en {}";
    PaceLegend => "Faint arc: where this pace ends at reset; amber: it runs out first", "Arco tenue: dónde acaba este ritmo al reinicio; ámbar: se agota antes";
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
    ApiCreditsTitle => "API credits", "Créditos de API";
    ApiLinked => "Linked {}", "Vinculada el {}";
    ApiBalance => "{} in credits", "{} en créditos";
    BreakdownTitle => "This week by where you used Claude", "Esta semana según dónde usaste Claude";
    PlanNameFree => "Free", "Gratuito";
    PlanTimes => "{}× usage", "{}× de uso";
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
    WaitingForFirst => "Asking for your usage…", "Pidiendo tu uso…";
    ProblemSignedOut => "Claude Code isn't signed in on this computer. Sign in to Claude Code, then press Refresh now.",
        "Claude Code no tiene sesión iniciada en este ordenador. Inicia sesión en Claude Code y pulsa Actualizar ahora.";
    ProblemSignInExpired => "Claude Code's sign-in has expired. Open Claude Code to renew it; Burnwarden picks it up by itself.",
        "La sesión de Claude Code ha caducado. Abre Claude Code para renovarla; Burnwarden la recoge solo.";
    ProblemSignInRefused => "Claude Code's sign-in isn't allowed to read usage. Sign in again in Claude Code with /login; Burnwarden picks it up by itself.",
        "La sesión de Claude Code no tiene permiso para leer el uso. Vuelve a iniciar sesión en Claude Code con /login; Burnwarden la recoge solo.";
    ProblemSignInUnreadable => "Burnwarden couldn't read Claude Code's sign-in file. Check that Claude Code is installed and signed in.",
        "Burnwarden no ha podido leer el archivo de inicio de sesión de Claude Code. Revisa que Claude Code esté instalado y con sesión iniciada.";
    ProblemRateLimited => "The usage service asked to slow down. Burnwarden will try again later.",
        "El servicio de uso pidió ir más despacio. Burnwarden lo volverá a intentar más tarde.";
    ProblemUnreachable => "The usage service couldn't be reached ({}). Check the connection; Burnwarden keeps trying.",
        "No se ha podido contactar con el servicio de uso ({}). Revisa la conexión; Burnwarden sigue intentándolo.";
    ProblemUnreadable => "The usage service answered in a way this version doesn't understand. Check for an update in Settings.",
        "El servicio de uso respondió de una forma que esta versión no entiende. Busca una actualización en Ajustes.";
    ShowingOlder => "Showing the figures from {}.", "Se muestran los datos de las {}.";
    ShowingOlderDay => "Showing the figures from {}.", "Se muestran los datos del {}.";
    DayAndTime => "{} at {}", "{} a las {}";

    // Settings
    SectionMeter => "Usage", "Uso";
    RefreshEvery => "Refresh every (minutes)", "Actualizar cada (minutos)";
    AlwaysOnTop => "Keep the window above other windows", "Mantener la ventana por encima de las demás";
    ShowBreakdown => "Show where the week's usage went", "Mostrar en qué se usó la semana";
    UnofficialNote => "Burnwarden asks the same usage service as Claude Code's /usage, with Claude Code's own sign-in, read-only. Anthropic doesn't document that service, so it may change.",
        "Burnwarden consulta el mismo servicio de uso que /usage de Claude Code, con la propia sesión de Claude Code y solo para leer. Anthropic no documenta ese servicio, así que puede cambiar.";
    SectionAppearance => "Appearance", "Apariencia";
    ThemeSystem => "System", "Sistema";
    ThemeLight => "Light", "Claro";
    ThemeDark => "Dark", "Oscuro";
    SectionLanguage => "Language", "Idioma";
    LanguageSystem => "System", "Sistema";
    LanguageEnglish => "English", "English";
    LanguageSpanish => "Español", "Español";
    SectionSystem => "System", "Sistema";
    CloseToTray => "Keep running in the tray when I close the window", "Seguir en la bandeja al cerrar la ventana";
    StartAtLogonTray => "Start at logon (in the tray)", "Iniciar al entrar en el sistema (en la bandeja)";
    StartAtLogon => "Start at logon", "Iniciar al entrar en el sistema";
    LogonFailed => "Could not change start at logon. The system didn't allow it.",
        "No se pudo cambiar el inicio al entrar en el sistema. El sistema no lo permitió.";
    SectionUpdates => "Updates", "Actualizaciones";
    SectionAbout => "About", "Acerca de";

    // About
    Author => "Author: {}", "Autor: {}";
    PublishedBy => "Published by", "Publicada por";
    License => "License:", "Licencia:";
    Credits => "Credits", "Créditos";
    CreditsIntro => "Burnwarden is built with these libraries. Each license is here to read.",
        "Burnwarden está hecha con estas bibliotecas. Cada licencia se puede leer aquí.";
    BackToAbout => "Back to About", "Volver a Acerca de";
    NotAffiliated => "Not made or endorsed by Anthropic. Claude is a trademark of Anthropic.",
        "No está hecha ni respaldada por Anthropic. Claude es una marca de Anthropic.";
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
    UpdateUpToDate => "Burnwarden is up to date (checked {}).", "Burnwarden está al día (comprobado {}).";
    UpdateAvailableLine => "Burnwarden {} is available (checked {}).", "Burnwarden {} está disponible (comprobado {}).";
    UpdateSkippedLine => "Burnwarden {} is available; you chose to skip it (checked {}).",
        "Burnwarden {} está disponible; elegiste saltártela (comprobado {}).";
    CheckedAt => "at {}", "a las {}";
    CheckedOn => "on {}", "el {}";
    CheckedNever => "never", "nunca";
    UpdateNoBuild => "Burnwarden {} is out, but has no build for this system yet.",
        "Ha salido Burnwarden {}, pero aún no hay versión para este sistema.";
    UpdateCheckFailed => "Couldn't check for updates: {}", "No se ha podido buscar actualizaciones: {}";
    UpdateBanner => "Burnwarden {} is available.", "Burnwarden {} está disponible.";
    UpdateAndRestart => "Update and restart", "Actualizar y reiniciar";
    UpdateSkip => "Skip this version", "Saltar esta versión";
    UpdateStopSkipping => "Stop skipping {}", "Dejar de saltar la versión {}";
    UpdateCancel => "Cancel", "Cancelar";
    UpdateDownloadingPercent => "Downloading Burnwarden {}… {}%", "Descargando Burnwarden {}… {} %";
    UpdateDownloadingSize => "Downloading Burnwarden {}… {} MiB", "Descargando Burnwarden {}… {} MiB";
    UpdateInstalledRestarting => "Burnwarden {} is installed. Restarting…", "Burnwarden {} está instalada. Reiniciando…";
    UpdateInstalling => "Installing Burnwarden {}…", "Instalando Burnwarden {}…";
    UpdateChecksumRefused => "The download of Burnwarden {} didn't match its checksum, so it wasn't installed.",
        "La descarga de Burnwarden {} no coincidía con su suma de comprobación, así que no se ha instalado.";
    UpdateSignatureRefused => "The download of Burnwarden {} isn't signed with Burnwarden's release key, so it wasn't installed.",
        "La descarga de Burnwarden {} no está firmada con la clave de publicación de Burnwarden, así que no se ha instalado.";
    UpdateDownloadFailed => "Burnwarden {} couldn't be downloaded: {}. Try again, or download it from {}",
        "No se ha podido descargar Burnwarden {}: {}. Vuelve a intentarlo o descárgala desde {}";
    UpdateReplaceFailed => "Burnwarden couldn't replace itself at {}: {}. Download it from the release page instead: {}",
        "Burnwarden no ha podido sustituirse en {}: {}. Descárgala desde la página de la versión: {}";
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
}
