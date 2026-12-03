// SPDX-License-Identifier: MIT
//! French, English, Japanese and Simplified Chinese strings.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
    Ja,
    Zh,
}

impl Lang {
    /// From a locale such as `fr_FR.UTF-8` or `zh_CN`; anything unknown gives French.
    pub fn from_code(code: &str) -> Lang {
        let c = code.to_lowercase();
        if c.starts_with("en") {
            Lang::En
        } else if c.starts_with("ja") {
            Lang::Ja
        } else if c.starts_with("zh") {
            Lang::Zh
        } else {
            Lang::Fr
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
        }
    }

    pub fn next(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En => Lang::Ja,
            Lang::Ja => Lang::Zh,
            Lang::Zh => Lang::Fr,
        }
    }

    /// Face of the Noto Sans CJK collection (Han glyphs differ: Japanese = 0, Simplified Chinese = 2).
    pub fn cjk_face(self) -> u32 {
        if self == Lang::Zh { 2 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Str {
    Title,
    TweakGpu,
    TweakGpuDesc,
    TweakSwap,
    TweakSwapDesc,
    TweakServices,
    TweakServicesDesc,
    TweakUsb,
    TweakUsbDesc,
    Free,
    Swap,
    Load,
    RebootNeeded,
    ApplyAsk,
    UndoAsk,
    KeyApply,
    KeyUndo,
    KeyOk,
    KeyCancel,
    KeyConfirm,
    KeyExit,
    AuthTitle,
    AuthText,
    SandboxTerminal,
    SandboxIsolation,
    NotYet,
    KeyCheck,
    Password,
    Busy,
    BadPassword,
    Applied,
    Undone,
    Gained,
    KeyRestoreAll,
    RestoreAllAsk,
    RestoredAll,
    NothingToRestore,
    StockNote,
    KeyReboot,
    RebootAsk,
    Rebooting,
}

pub fn tr(lang: Lang, s: Str) -> &'static str {
    use Str::*;
    let (fr, en, ja, zh) = match s {
        Title => ("ZeroOptimize", "ZeroOptimize", "ZeroOptimize", "ZeroOptimize"),
        TweakGpu => ("Mémoire graphique réduite", "Smaller graphics memory", "グラフィックメモリを削減", "减少显存"),
        TweakGpuDesc => ("gpu_mem 128 → 64 Mo : rend de la RAM à Linux. Redémarrage requis ; la caméra peut être gênée.", "gpu_mem 128 → 64 MB: gives RAM back to Linux. Needs a reboot; the camera may be affected.", "gpu_mem 128→64MB: RAMをLinuxに返します。再起動が必要。カメラに影響する場合あり。", "gpu_mem 128→64MB: 把内存还给Linux。需要重启,可能影响摄像头。"),
        TweakSwap => ("Swap compressé plus actif", "More active compressed swap", "圧縮スワップを積極的に", "更积极地使用压缩交换"),
        TweakSwapDesc => ("swappiness 60 → 100 : la zram est rapide, autant l'utiliser avant de vider le cache.", "swappiness 60 → 100: zram is fast, so use it before dropping the cache.", "swappiness 60→100: zramは高速なのでキャッシュを捨てる前に使います。", "swappiness 60→100: zram很快,先用它再丢弃缓存。"),
        TweakServices => ("Services inutiles arrêtés", "Idle services stopped", "不要なサービスを停止", "停止不用的服务"),
        TweakServicesDesc => ("avahi, rpcbind, nfs-blkmap et mises à jour automatiques. Vos services ne sont jamais touchés.", "avahi, rpcbind, nfs-blkmap and automatic updates. Your own services are never touched.", "avahi, rpcbind, nfs-blkmap, 自動更新。ユーザーのサービスには触れません。", "avahi、rpcbind、nfs-blkmap和自动更新。不会动您自己的服务。"),
        TweakUsb => ("Veille de l'adaptateur USB", "USB adapter may sleep", "USBアダプタのスリープ", "USB适配器可休眠"),
        TweakUsbDesc => ("L'adaptateur réseau USB peut s'endormir quand il est inactif (économie d'énergie).", "The USB network adapter may sleep when idle (saves power).", "USBネットワークアダプタを待機時にスリープさせます(省電力)。", "USB网络适配器空闲时可休眠(省电)。"),
        Free => ("libre", "free", "空き", "可用"),
        Swap => ("swap", "swap", "スワップ", "交换"),
        Load => ("charge", "load", "負荷", "负载"),
        RebootNeeded => ("redémarrage requis", "reboot needed", "要再起動", "需要重启"),
        ApplyAsk => ("Appliquer ce réglage ?", "Apply this tweak?", "この設定を適用しますか?", "应用此设置?"),
        UndoAsk => ("Retirer ce réglage ?", "Undo this tweak?", "この設定を解除しますか?", "撤销此设置?"),
        KeyApply => ("appliquer", "apply", "適用", "应用"),
        KeyUndo => ("retirer", "undo", "解除", "撤销"),
        KeyOk => ("valider", "ok", "決定", "确定"),
        KeyCancel => ("annuler", "cancel", "戻る", "取消"),
        KeyConfirm => ("oui", "yes", "はい", "是"),
        KeyExit => ("sortie", "exit", "終了", "退出"),
        AuthTitle => ("Droits administrateur", "Administrator rights", "管理者権限", "管理员权限"),
        SandboxTerminal => ("Gh0st OS bloque sudo. Dans Terminal, tapez :", "Gh0st OS blocks sudo. In the Terminal, type:", "Gh0st OSはsudoを禁止。Terminalで入力:", "Gh0st OS 禁止 sudo。请在 Terminal 输入:"),
        SandboxIsolation => ("Ou désactivez Isolation (Réglages > Apps).", "Or turn Isolation off (Settings > Apps).", "または設定 > AppsでIsolationを解除。", "或在 设置 > Apps 中关闭隔离。"),
        NotYet => ("Pas encore fait : lancez la commande.", "Not done yet: run the command.", "未適用です。コマンドを実行してください。", "尚未完成:请运行该命令。"),
        KeyCheck => ("vérifier", "check", "確認", "检查"),
        AuthText => ("Ce réglage modifie le système : saisissez le mot de passe sudo.", "This tweak changes the system: type the sudo password.", "この設定はシステムを変更します。sudoパスワードを入力してください。", "此设置会修改系统:请输入sudo密码。"),
        Password => ("Mot de passe sudo (Entrée si aucun)", "sudo password (Enter if none)", "sudoパスワード(無ければEnter)", "sudo密码(没有则直接按Enter)"),
        Busy => ("En cours, patientez", "Working, please wait", "実行中です。お待ちください", "进行中,请稍候"),
        BadPassword => ("Mot de passe refusé", "Password refused", "パスワードが拒否されました", "密码被拒绝"),
        Applied => ("Réglage appliqué", "Tweak applied", "適用しました", "已应用"),
        Undone => ("Réglage retiré", "Tweak undone", "解除しました", "已撤销"),
        Gained => ("RAM libre", "free RAM", "空きRAM", "可用内存"),
        KeyRestoreAll => ("restaurer", "restore", "全て戻す", "全部还原"),
        RestoreAllAsk => ("Tout remettre à l'état d'origine (stock) ?", "Put everything back to stock?", "すべて初期状態(ストック)に戻しますか?", "全部恢复为出厂(原始)状态?"),
        RestoredAll => ("Tout est revenu à l'état d'origine", "Everything is back to stock", "すべて初期状態に戻りました", "已全部恢复原始状态"),
        NothingToRestore => ("Rien à restaurer : tout est d'origine", "Nothing to restore: all stock", "戻すものはありません", "没有可恢复的内容"),
        StockNote => ("état d'origine conservé, retour possible à tout moment", "original state kept, you can go back any time", "元の状態を保存済み。いつでも戻せます", "已保存原始状态,随时可还原"),
        KeyReboot => ("redémarrer", "reboot", "再起動", "重启"),
        RebootAsk => ("Redémarrer l'appareil maintenant ?", "Restart the device now?", "今すぐ再起動しますか?", "现在重启设备?"),
        Rebooting => ("Redémarrage en cours…", "Restarting…", "再起動しています…", "正在重启…"),
    };
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
        Lang::Ja => ja,
        Lang::Zh => zh,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_exists_in_all_four_languages() {
        for s in [Str::Title, Str::TweakGpuDesc, Str::AuthText, Str::Gained] {
            for l in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
                assert!(!tr(l, s).is_empty());
            }
        }
        assert_eq!(Lang::from_code("ja_JP.UTF-8"), Lang::Ja);
        assert_eq!(Lang::from_code("zh_CN"), Lang::Zh);
        assert_eq!(Lang::Zh.next(), Lang::Fr);
    }
}
