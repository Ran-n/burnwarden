/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.434990
+ Revised: 	2026/12/27 20:21:32.462395
*/

//! Every text with its English, Spanish and Galician wording, one entry each.

texts! {
    AppName => "BurnWarden", "BurnWarden", "BurnWarden";
    AppDescription => "Shows how much of your Claude plan you've used: the session, the week, each model, and your extra-usage credits.",
        "Muestra cuánto has usado de tu plan de Claude: la sesión, la semana, cada modelo y tus créditos de uso adicional.",
        "Mostra canto levas usado do teu plan de Claude: a sesión, a semana, cada modelo e os teus créditos de uso adicional.";

    // Shell
    NavMeter => "Usage", "Uso", "Uso";
    NavSettings => "Settings", "Ajustes", "Axustes";
    PinOnTop => "Keep the window above other windows", "Mantener la ventana por encima de las demás",
        "Manter a xanela por riba das demais";
    UnpinOnTop => "Stop keeping the window above other windows", "Dejar de mantener la ventana por encima de las demás",
        "Deixar de manter a xanela por riba das demais";
    CloseWindow => "Close", "Cerrar", "Pechar";
    NavCredits => "Credits", "Créditos", "Créditos";
    NavResets => "Resets", "Reinicios", "Reinicios";
    NavActivity => "Activity", "Actividad", "Actividade";
    SettingsGeneral => "General", "General", "Xeral";
    HideToTray => "Hide to tray — keeps running; open it again from the tray icon",
        "Ocultar en la bandeja: sigue funcionando; vuelve a abrirla desde el icono de la bandeja",
        "Agochar na bandexa: segue funcionando; volve abrila desde a icona da bandexa";
    NoTray => "This desktop has no tray, so the window can't be hidden.",
        "Este escritorio no tiene bandeja, así que la ventana no se puede ocultar.",
        "Este escritorio non ten bandexa, así que a xanela non se pode agochar.";
    Dismiss => "Dismiss", "Cerrar", "Pechar";
    SettingsNotSaved => "Couldn't save the settings. Check that your user folder isn't full or read-only.",
        "No se han podido guardar los ajustes. Revisa que tu carpeta de usuario no esté llena ni sea de solo lectura.",
        "Non se puideron gardar os axustes. Comproba que o teu cartafol de usuario non estea cheo nin sexa de só lectura.";
    LicencesNotOpened => "Couldn't open the third-party licences. Check that your user folder isn't full or read-only, and that Windows has a program for .txt files.",
        "No se han podido abrir las licencias de terceros. Revisa que tu carpeta de usuario no esté llena ni sea de solo lectura, y que Windows tenga un programa para los archivos .txt.",
        "Non se puideron abrir as licenzas de terceiros. Comproba que o teu cartafol de usuario non estea cheo nin sexa de só lectura, e que Windows teña un programa para os ficheiros .txt.";
    SettingsLostOnQuit => "BurnWarden couldn't save your last changes to the settings, so they are lost. Change them again when you next start BurnWarden.",
        "BurnWarden no ha podido guardar tus últimos cambios en los ajustes, así que se han perdido. Vuelve a cambiarlos la próxima vez que abras BurnWarden.",
        "BurnWarden non puido gardar os teus últimos cambios nos axustes, así que se perderon. Volve facelos a próxima vez que abras BurnWarden.";
    SettingsDamaged => "The settings file was damaged, so the defaults are in use.",
        "El archivo de ajustes estaba dañado, así que se usan los valores por defecto.",
        "O ficheiro de axustes estaba danado, así que se usan os valores predeterminados.";
    StartFailed => "BurnWarden couldn't start. Its log has the details: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden no ha podido arrancar. Su registro tiene los detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden non puido arrancar. O seu rexistro ten os detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs";
    WindowFailed => "BurnWarden couldn't open its window; it stays in the tray. Its log has the details: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden no ha podido abrir su ventana; sigue en la bandeja. Su registro tiene los detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs",
        "BurnWarden non puido abrir a súa xanela; segue na bandexa. O seu rexistro ten os detalles: %APPDATA%\\Breren\\burnwarden\\data\\logs";
    NoHomeFolder => "BurnWarden couldn't find your user folders, so it can't start. Sign in to Windows with your own account and try again.",
        "BurnWarden no ha encontrado tus carpetas de usuario, así que no puede arrancar. Inicia sesión en Windows con tu propia cuenta y vuelve a intentarlo.",
        "BurnWarden non atopou os teus cartafoles de usuario, así que non pode arrancar. Inicia sesión en Windows coa túa propia conta e téntao de novo.";
    RelaunchFailed => "BurnWarden was updated, but the new version couldn't be started. Start BurnWarden again.",
        "BurnWarden se ha actualizado, pero la versión nueva no ha podido arrancar. Vuelve a abrir BurnWarden.",
        "BurnWarden actualizouse, pero a versión nova non puido arrancar. Volve abrir BurnWarden.";
    SetupNotStarted => "BurnWarden's update wasn't installed: its installer couldn't be started. BurnWarden opens again at the version you have.",
        "No se ha instalado la actualización de BurnWarden: su instalador no ha podido arrancar. BurnWarden se vuelve a abrir en la versión que tienes.",
        "Non se instalou a actualización de BurnWarden: o seu instalador non puido arrancar. BurnWarden volve abrirse na versión que tes.";
    SetupStartFailed => "BurnWarden's update wasn't installed: its installer couldn't be started. Start BurnWarden again to go on with this version.",
        "No se ha instalado la actualización de BurnWarden: su instalador no ha podido arrancar. Vuelve a abrir BurnWarden para seguir con esta versión.",
        "Non se instalou a actualización de BurnWarden: o seu instalador non puido arrancar. Volve abrir BurnWarden para seguir con esta versión.";
    NotAnswering => "BurnWarden is already running, but didn't answer. Quit it from its tray icon or Task Manager, then start it again.",
        "BurnWarden ya está en marcha, pero no ha respondido. Ciérralo desde su icono de la bandeja o el Administrador de tareas y vuelve a abrirlo.",
        "BurnWarden xa está en marcha, pero non respondeu. Péchao desde a súa icona da bandexa ou desde o Xestor de tarefas e volve abrilo.";
    LogsUnavailable => "BurnWarden couldn't open its log file, so this run keeps no log. Check that your user folder isn't full or read-only.",
        "BurnWarden no ha podido abrir su archivo de registro, así que esta vez no guarda registro. Revisa que tu carpeta de usuario no esté llena ni sea de solo lectura.",
        "BurnWarden non puido abrir o seu ficheiro de rexistro, así que desta vez non garda rexistro. Comproba que o teu cartafol de usuario non estea cheo nin sexa de só lectura.";
    SettingsUnreadable => "The settings file couldn't be read, so the defaults are in use and your changes won't be saved until BurnWarden restarts.",
        "No se ha podido leer el archivo de ajustes, así que se usan los valores por defecto y tus cambios no se guardarán hasta que BurnWarden se reinicie.",
        "Non se puido ler o ficheiro de axustes, así que se usan os valores predeterminados e os teus cambios non se gardarán ata que BurnWarden se reinicie.";

    // Tray
    TrayOpen => "Open {}", "Abrir {}", "Abrir {}";
    TrayRefresh => "Refresh now", "Actualizar ahora", "Actualizar agora";
    TrayQuit => "Quit", "Salir", "Saír";
    TraySummary => "Session {} · Week {}", "Sesión {} · Semana {}", "Sesión {} · Semana {}";

    // Meter
    GaugeSession => "Session", "Sesión", "Sesión";
    GaugeWeekly => "Week", "Semana", "Semana";
    GaugeWeeklyModel => "{} week", "Semana {}", "Semana {}";
    NotStarted => "Starts when used", "Empieza al usarse", "Comeza ao usarse";
    ShareOther => "Other", "Otros", "Outros";
    UsedWord => "used", "usado", "usado";
    LockedSession => "Session used up", "Sesión agotada", "Sesión esgotada";
    LockedWeek => "Week used up", "Semana agotada", "Semana esgotada";
    LockedOnCredits => "Using extra-usage credits: {}", "Usando créditos de uso adicional: {}", "Usando créditos de uso adicional: {}";
    BackAt => "Back at {}", "Vuelves a las {}", "Volves ás {}";
    BackOn => "Back on {}", "Vuelves el {}", "Volves o {}";
    DurationLive => "{} d {}", "{} d {}", "{} d {}";
    PaceRunsOutIn => "Runs out in {}", "Se agota en {}", "Esgótase en {}";
    // Spanish says no "quedan": the longer words wouldn't leave room for the seconds.
    PromoLeft => "{}× usage · {} left", "Uso {}× · {}", "Uso {}× · {}";
    PromoNoMultipleLeft => "Usage promotion · {} left", "Promoción de uso · {}", "Promoción de uso · {}";
    ResetsIn => "Resets in {}", "Reinicio en {}", "Reinicio en {}";
    ResetsSoon => "Resets any moment", "Se reinicia en cualquier momento", "Reiníciase en calquera momento";
    CreditsTitle => "Extra-usage credits", "Créditos de uso adicional", "Créditos de uso adicional";
    CreditsUsed => "{} of {} this month", "{} de {} este mes", "{} de {} este mes";
    CreditsUsedNoCap => "{} used this month", "{} usados este mes", "{} usados este mes";
    CreditsOn => "On: used when you reach a plan limit", "Activados: se usan al llegar a un límite del plan",
        "Activados: úsanse ao chegar a un límite do plan";
    CreditsOff => "Off", "Desactivados", "Desactivados";
    CreditsOffReason => "Off ({})", "Desactivados ({})", "Desactivados ({})";
    CreditsReasonOutOfCredits => "no credits left", "no quedan créditos", "non quedan créditos";
    ResetsTitle => "Limit resets", "Reinicios de límite", "Reinicios de límite";
    ResetsLeft => "{} of {} left", "Quedan {} de {}", "Quedan {} de {}";
    ResetsLeftOne => "1 of {} left", "Queda 1 de {}", "Queda 1 de {}";
    ResetsLeftOfUnknown => "{} left", "Quedan {}", "Quedan {}";
    ResetsLeftOneOfUnknown => "1 left", "Queda 1", "Queda 1";
    ResetExpired => "Expired on {}", "Vencido el {}", "Caducou o {}";
    ResetUsed => "Used", "Usado", "Usado";
    ResetUseBy => "Use by {}", "Úsalo hasta el {}", "Úsao ata o {}";
    ResetUseNow => "Use on claude.ai", "Usar en claude.ai", "Usar en claude.ai";
    ResetOffer => "Free reset available: {}", "Tienes un reinicio gratis: {}", "Tes un reinicio gratuíto: {}";
    ApiCreditsTitle => "API credits", "Créditos de API", "Créditos de API";
    ApiLinked => "Linked {}", "Vinculada el {}", "Vinculada o {}";
    ApiBalance => "{} in credits", "{} en créditos", "{} en créditos";
    BreakdownTitle => "This week by where you used Claude", "Esta semana según dónde usaste Claude",
        "Esta semana segundo onde usaches Claude";
    PlanNameFree => "Free", "Gratuito", "Gratuíto";
    NoCredits => "No extra-usage credits or linked API organisation yet.",
        "Aún no hay créditos de uso adicional ni organización de API vinculada.",
        "Aínda non hai créditos de uso adicional nin organización de API vinculada.";
    NoResets => "Your plan has no limit resets right now.", "Tu plan no tiene reinicios de límite ahora mismo.",
        "O teu plan non ten reinicios de límite agora mesmo.";
    NoActivity => "Nothing used this week yet.", "Aún no se ha usado nada esta semana.", "Aínda non se usou nada esta semana.";
    RefreshNow => "Refresh now", "Actualizar ahora", "Actualizar agora";
    NoLimits => "Your plan reports no limits right now.", "Tu plan no informa de límites ahora mismo.",
        "O teu plan non informa de límites agora mesmo.";
    Refreshing => "Refreshing…", "Actualizando…", "Actualizando…";
    UpdatedAt => "Updated {}", "Actualizado a las {}", "Actualizado ás {}";
    UpdatedOn => "Updated {}", "Actualizado el {}", "Actualizado o {}";
    NextTryAt => "next try {}", "reintento a las {}", "novo intento ás {}";
    NoFigures => "No figures yet.", "Aún no hay datos.", "Aínda non hai datos.";
    WaitingForFirst => "Asking for your usage…", "Pidiendo tu uso…", "Pedindo o teu uso…";
    ProblemSignedOut => "Claude Code isn't signed in on this computer. Sign in to Claude Code, then press Refresh now.",
        "Claude Code no tiene sesión iniciada en este ordenador. Inicia sesión en Claude Code y pulsa Actualizar ahora.",
        "Claude Code non ten a sesión iniciada neste ordenador. Inicia sesión en Claude Code e preme Actualizar agora.";
    ProblemSignInExpired => "Claude Code's sign-in has expired. Open Claude Code to renew it; BurnWarden picks it up by itself.",
        "La sesión de Claude Code ha caducado. Abre Claude Code para renovarla; BurnWarden la recoge solo.",
        "A sesión de Claude Code caducou. Abre Claude Code para renovala; BurnWarden recóllea só.";
    ProblemSignInRefused => "Claude Code's sign-in isn't allowed to read usage. Sign in again in Claude Code with /login; BurnWarden picks it up by itself.",
        "La sesión de Claude Code no tiene permiso para leer el uso. Vuelve a iniciar sesión en Claude Code con /login; BurnWarden la recoge solo.",
        "A sesión de Claude Code non ten permiso para ler o uso. Volve iniciar sesión en Claude Code con /login; BurnWarden recóllea só.";
    ProblemSignInUnreadable => "BurnWarden couldn't read Claude Code's sign-in file. Check that Claude Code is installed and signed in.",
        "BurnWarden no ha podido leer el archivo de inicio de sesión de Claude Code. Revisa que Claude Code esté instalado y con sesión iniciada.",
        "BurnWarden non puido ler o ficheiro de inicio de sesión de Claude Code. Comproba que Claude Code estea instalado e coa sesión iniciada.";
    ProblemRateLimited => "The usage service asked to slow down. BurnWarden will try again later.",
        "El servicio de uso pidió ir más despacio. BurnWarden lo volverá a intentar más tarde.",
        "O servizo de uso pediu ir máis amodo. BurnWarden volverao tentar máis tarde.";
    ProblemUnreachable => "The usage service couldn't be reached ({}). Check the connection; BurnWarden keeps trying.",
        "No se ha podido contactar con el servicio de uso ({}). Revisa la conexión; BurnWarden sigue intentándolo.",
        "Non se puido contactar co servizo de uso ({}). Comproba a conexión; BurnWarden segue intentándoo.";
    ProblemUnreadable => "The usage service answered in a way this version doesn't understand. Check for an update in Settings.",
        "El servicio de uso respondió de una forma que esta versión no entiende. Busca una actualización en Ajustes.",
        "O servizo de uso respondeu dun xeito que esta versión non entende. Busca unha actualización en Axustes.";
    DayAndTime => "{} at {}", "{} a las {}", "{} ás {}";

    // Settings
    RefreshEvery => "Refresh every (minutes)", "Actualizar cada (minutos)", "Actualizar cada (minutos)";
    AlwaysOnTop => "Keep the window above other windows", "Mantener la ventana por encima de las demás",
        "Manter a xanela por riba das demais";
    ShowBreakdown => "Show where the week's usage went", "Mostrar en qué se usó la semana", "Amosar en que se usou a semana";
    Theme => "Theme", "Tema", "Tema";
    ThemeSystem => "System", "Sistema", "Sistema";
    ThemeLight => "Light", "Claro", "Claro";
    ThemeDark => "Dark", "Oscuro", "Escuro";
    SectionLanguage => "Language", "Idioma", "Idioma";
    CloseToTray => "Keep running in the tray when I close the window", "Seguir en la bandeja al cerrar la ventana",
        "Seguir na bandexa ao pechar a xanela";
    StartAtLogonTray => "Start at logon (in the tray)", "Iniciar al entrar en el sistema (en la bandeja)",
        "Iniciar ao entrar no sistema (na bandexa)";
    StartAtLogon => "Start at logon", "Iniciar al entrar en el sistema", "Iniciar ao entrar no sistema";
    LogonFailed => "Couldn't change start at logon: Windows didn't allow it. A security program or your organisation may block it; allow BurnWarden there and try again.",
        "No se ha podido cambiar el inicio al entrar en el sistema: Windows no lo ha permitido. Puede que lo bloquee un programa de seguridad o tu organización; permite BurnWarden ahí y vuelve a intentarlo.",
        "Non se puido cambiar o inicio ao entrar no sistema: Windows non o permitiu. Pode que o bloquee un programa de seguridade ou a túa organización; permite BurnWarden aí e téntao de novo.";
    SectionUpdates => "Updates", "Actualizaciones", "Actualizacións";
    SectionAbout => "About", "Acerca de", "Acerca de";

    // About
    Author => "Author: {}", "Autor: {}", "Autor: {}";
    BackToUsage => "Back to your usage", "Volver a tu uso", "Volver ao teu uso";
    PublishedBy => "Published by", "Publicada por", "Publicada por";
    License => "Licence:", "Licencia:", "Licenza:";
    ThirdPartyLicences => "Third-party licences", "Licencias de terceros", "Licenzas de terceiros";
    NotAffiliated => "Unofficial: not made or endorsed by Anthropic, whose usage service may change. Claude is its trademark.",
        "No oficial: ni hecha ni respaldada por Anthropic, cuyo servicio de uso puede cambiar. Claude es una marca suya.",
        "Non oficial: nin feita nin avalada por Anthropic, cuxo servizo de uso pode cambiar. Claude é unha marca súa.";
    SourceCode => "Source code", "Código fuente", "Código fonte";
    Changelog => "Changelog", "Cambios", "Cambios";
    ReportProblem => "Report a problem", "Informar de un problema", "Informar dun problema";
    Releases => "Releases", "Versiones", "Versións";
    BuildFromSource => "Built from source", "Compilada desde el código fuente", "Compilada desde o código fonte";

    // Updates
    UpdateVersion => "Version {} · {}", "Versión {} · {}", "Versión {} · {}";
    UpdateReleaseBuild => "{} release", "versión publicada para {}", "versión publicada para {}";
    UpdateSourceBuild => "This copy was built from source. Update it with git pull and a new build.",
        "Esta copia se compiló desde el código fuente. Actualízala con git pull y una compilación nueva.",
        "Esta copia compilouse desde o código fonte. Actualízaa con git pull e unha compilación nova.";
    UpdateCheckAutomatically => "Check for updates automatically", "Buscar actualizaciones automáticamente",
        "Buscar actualizacións automaticamente";
    UpdateCheckNow => "Check now", "Buscar ahora", "Buscar agora";
    UpdateChecking => "Checking for updates…", "Buscando actualizaciones…", "Buscando actualizacións…";
    UpdateNotChecked => "Not checked yet.", "Aún no se ha comprobado.", "Aínda non se comprobou.";
    UpdateLastChecked => "Last checked {}.", "Última comprobación: {}.", "Última comprobación: {}.";
    UpdateUpToDate => "BurnWarden is up to date (checked {}).", "BurnWarden está al día (comprobado {}).",
        "BurnWarden está ao día (comprobado {}).";
    UpdateAvailableLine => "BurnWarden {} is available (checked {}).", "BurnWarden {} está disponible (comprobado {}).",
        "BurnWarden {} está dispoñible (comprobado {}).";
    UpdateSkippedLine => "BurnWarden {} is available; you chose to skip it (checked {}).",
        "BurnWarden {} está disponible; elegiste saltártela (comprobado {}).",
        "BurnWarden {} está dispoñible; escolliches saltala (comprobado {}).";
    CheckedAt => "at {}", "a las {}", "ás {}";
    CheckedOn => "on {}", "el {}", "o {}";
    CheckedNever => "never", "nunca", "nunca";
    UpdateNoBuild => "BurnWarden {} is out, but has no build for this system yet.",
        "Ha salido BurnWarden {}, pero aún no hay versión para este sistema.",
        "Saíu BurnWarden {}, pero aínda non hai versión para este sistema.";
    UpdateCheckFailed => "Couldn't check for updates: {}", "No se ha podido buscar actualizaciones: {}",
        "Non se puideron buscar actualizacións: {}";
    UpdateBanner => "BurnWarden {} is available.", "BurnWarden {} está disponible.", "BurnWarden {} está dispoñible.";
    UpdateAndRestart => "Update and restart", "Actualizar y reiniciar", "Actualizar e reiniciar";
    UpdateSkip => "Skip this version", "Saltar esta versión", "Saltar esta versión";
    UpdateStopSkipping => "Stop skipping {}", "Dejar de saltar la versión {}", "Deixar de saltar a versión {}";
    UpdateOpenPage => "Open the release page", "Abrir la página de la versión", "Abrir a páxina da versión";
    UpdateCancel => "Cancel", "Cancelar", "Cancelar";
    UpdateDownloadingPercent => "Downloading BurnWarden {}… {}%", "Descargando BurnWarden {}… {} %",
        "Descargando BurnWarden {}… {} %";
    UpdateDownloadingSize => "Downloading BurnWarden {}… {} MiB", "Descargando BurnWarden {}… {} MiB",
        "Descargando BurnWarden {}… {} MiB";
    UpdateInstalledRestarting => "BurnWarden {} is installed. Restarting…", "BurnWarden {} está instalada. Reiniciando…",
        "BurnWarden {} está instalada. Reiniciando…";
    UpdateInstalling => "Installing BurnWarden {}…", "Instalando BurnWarden {}…", "Instalando BurnWarden {}…";
    UpdateChecksumRefused => "The download of BurnWarden {} didn't match its checksum, so it wasn't installed.",
        "La descarga de BurnWarden {} no coincidía con su suma de comprobación, así que no se ha instalado.",
        "A descarga de BurnWarden {} non coincidía coa súa suma de comprobación, así que non se instalou.";
    UpdateSignatureRefused => "The download of BurnWarden {} isn't signed with BurnWarden's release key, so it wasn't installed.",
        "La descarga de BurnWarden {} no está firmada con la clave de publicación de BurnWarden, así que no se ha instalado.",
        "A descarga de BurnWarden {} non está asinada coa clave de publicación de BurnWarden, así que non se instalou.";
    UpdateDownloadFailed => "BurnWarden {} couldn't be downloaded: {}. Try again, or download it from its release page.",
        "No se ha podido descargar BurnWarden {}: {}. Vuelve a intentarlo o descárgala desde la página de la versión.",
        "Non se puido descargar BurnWarden {}: {}. Téntao de novo ou descárgaa desde a páxina da versión.";
    UpdateReplaceFailed => "BurnWarden couldn't replace itself at {}: {}. Download it from the release page instead.",
        "BurnWarden no ha podido sustituirse en {}: {}. Descárgala desde la página de la versión.",
        "BurnWarden non puido substituírse en {}: {}. Descárgaa desde a páxina da versión.";
    UpdateSetupFailed => "BurnWarden {} couldn't be installed: its installer stopped before it finished (its log: {}). Download it from the release page instead.",
        "No se ha podido instalar BurnWarden {}: su instalador se detuvo antes de terminar (su registro: {}). Descárgala desde la página de la versión.",
        "Non se puido instalar BurnWarden {}: o seu instalador detívose antes de rematar (o seu rexistro: {}). Descárgaa desde a páxina da versión.";
    ReasonTimeout => "the request timed out", "la petición tardó demasiado", "a petición tardou demasiado";
    ReasonHostNotFound => "the server couldn't be found", "no se ha encontrado el servidor", "non se atopou o servidor";
    ReasonConnectionFailed => "the connection failed", "la conexión ha fallado", "a conexión fallou";
    ReasonTooLarge => "the answer was too large", "la respuesta era demasiado grande", "a resposta era demasiado grande";
    ReasonNotHttps => "the server didn't use HTTPS", "el servidor no usaba HTTPS", "o servidor non usaba HTTPS";
    ReasonTls => "the secure connection failed", "la conexión segura ha fallado", "a conexión segura fallou";
    ReasonStatus => "the server answered {}", "el servidor respondió {}", "o servidor respondeu {}";
    ReasonUnreadable => "the answer wasn't readable", "la respuesta no se podía leer", "a resposta non se podía ler";
    ReasonCrashed => "the check stopped unexpectedly", "la comprobación se detuvo inesperadamente", "a comprobación detívose de forma inesperada";
    ReasonStalled => "the download stalled", "la descarga se quedó parada", "a descarga quedou parada";
    ReasonInterrupted => "the download stopped unexpectedly", "la descarga se detuvo de forma inesperada",
        "a descarga detívose de forma inesperada";
    ReasonTookTooLong => "the download took too long", "la descarga tardó demasiado", "a descarga tardou demasiado";
    ReasonTruncated => "the download didn't arrive whole", "la descarga no llegó completa", "a descarga non chegou completa";
    ReasonDisk => "it couldn't be saved", "no se ha podido guardar", "non se puido gardar";
    ReasonReplace => "the old program couldn't be replaced", "no se ha podido sustituir el programa anterior",
        "non se puido substituír o programa anterior";
    ReasonCancelled => "the update was cancelled", "se canceló la actualización", "cancelouse a actualización";
    ReasonNoPermission => "administrator permission wasn't given", "no se ha dado permiso de administrador",
        "non se deu permiso de administrador";
    ReasonHelperUnsigned => "its signature isn't from a release key", "su firma no es de una clave de publicación",
        "a súa sinatura non é dunha clave de publicación";
    ReasonHelperWrongStatement => "its signature is for another file or version", "su firma es de otro archivo o versión",
        "a súa sinatura é doutro ficheiro ou versión";
    ReasonHelperNotNewer => "it isn't newer than this copy", "no es más reciente que esta copia", "non é máis recente ca esta copia";
    ReasonHelperSetup => "the installer couldn't be started", "no se ha podido iniciar el instalador",
        "non se puido iniciar o instalador";
    ReasonHelperChecksum => "the copy beside the program doesn't match the download", "la copia junto al programa no coincide con la descarga",
        "a copia xunto ao programa non coincide coa descarga";

    // Durations
    DurationDaysHours => "{} d {} h", "{} d {} h", "{} d {} h";
    DurationHoursMinutes => "{} h {} min", "{} h {} min", "{} h {} min";
    DurationMinutes => "{} min", "{} min", "{} min";
    UnitDays => "{}d", "{}d", "{}d";
    UnitHours => "{}h", "{}h", "{}h";
    UnitMinutes => "{}m", "{}m", "{}m";
    UnitSeconds => "{}s", "{}s", "{}s";
}
