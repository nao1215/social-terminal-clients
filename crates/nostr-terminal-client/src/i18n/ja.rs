pub(super) const TABLE: terminal_kit::i18n::Table = &[
    (
        "Save the secret key in a file, run chmod 600, then enter its path.",
        "秘密鍵をファイルに保存し、chmod 600 を実行してからパスを入力してください。",
    ),
    (
        "Enter a key file path or a NIP-46 bunker URI.",
        "鍵ファイルのパスか NIP-46 bunker URI を入力してください。",
    ),
    (
        "Enter a valid public key as hex, npub or nprofile.",
        "有効な公開鍵を16進数、npub または nprofile で入力してください。",
    ),
    (
        "Cannot resolve the key file path.",
        "鍵ファイルのパスを解決できません。",
    ),
    (
        "Public key is required for a bunker or read-only account.",
        "bunker または読み取り専用アカウントには公開鍵が必要です。",
    ),
    ("Account name [main]: ", "アカウント名 [main]: "),
    (
        "Key file path or bunker URI (not shown as you type): ",
        "鍵ファイルのパスか bunker URI（入力は表示しません）: ",
    ),
    ("Key file:", "鍵ファイル:"),
    (
        "Signing with the NIP-46 bunker.",
        "NIP-46 の bunker で署名します。",
    ),
    (
        "Saved the account {} and switched to it. Run nstr to open it.",
        "アカウント {} を保存して切り替えました。nstr で開けます。",
    ),
    (
        "Public key (hex, npub or nprofile): ",
        "公開鍵（16進数、npub または nprofile）: ",
    ),
    (
        "Enter 1 to 16 relays, one per line or comma separated; an empty line finishes.",
        "リレーを1〜16個、1行ずつかカンマ区切りで入力してください。空行で完了します。",
    ),
    ("Relay URL: ", "リレー URL: "),
    (
        "Login cancelled: end of input.",
        "入力が終了したためログインを中止しました。",
    ),
    ("Login cancelled.", "ログインを中止しました。"),
    ("Login input is too long.", "ログインの入力が長すぎます。"),
    (
        "Login input must be UTF-8.",
        "ログインの入力は UTF-8 にしてください。",
    ),
    ("Log in to Nostr", "Nostr にログイン"),
    (
        "Your key stays in your file. Use nsec or 64-hex and chmod 600.\nEnter a file path or NIP-46 bunker URI, never the secret key.\nTab or enter checks the file.",
        "鍵は自分のファイルに保持されます。nsec か64桁の16進数で保存し chmod 600 を実行してください。\n秘密鍵ではなくファイルのパスか NIP-46 bunker URI を入力します。\ntab か enter でファイルを確かめます。",
    ),
    ("Account name", "アカウント名"),
    (
        "Key file path or bunker URI",
        "鍵ファイルのパスか bunker URI",
    ),
    (
        "Public key (hex, npub or nprofile)",
        "公開鍵（16進数、npub または nprofile）",
    ),
    (
        "Public key (derived from key file)",
        "公開鍵（鍵ファイルから導出）",
    ),
    (
        "Relays (1–16, comma separated, such as wss://relay.damus.io)",
        "リレー（1〜16個、カンマ区切り。例 wss://relay.damus.io）",
    ),
    (
        "tab / shift+tab field · enter next / save on relays\nctrl+s save · ctrl+u clear · esc quit",
        "tab / shift+tab 項目移動 · enter 次へ / リレー欄で保存\nctrl+s 保存 · ctrl+u 消去 · esc 終了",
    ),
    (
        "account names use 1–64 ASCII letters, digits, - or _",
        "アカウント名には半角英数字、-、_ を1〜64文字使ってください",
    ),
    (
        "keyFile and bunker cannot be configured together",
        "鍵ファイルと bunker は同時に指定できません",
    ),
    (
        "key file does not match publicKey",
        "鍵ファイルと公開鍵が一致しません",
    ),
    (
        "keyFile must be a regular file, not a symlink",
        "鍵ファイルにはシンボリックリンクではなく通常のファイルを指定してください",
    ),
    (
        "key file must be a regular file of at most 1024 bytes",
        "鍵ファイルは1024バイト以下の通常のファイルにしてください",
    ),
    (
        "key file must be accessible only to its owner; run chmod 600 on it",
        "鍵ファイルの権限を所有者のみ読み書き可能にしてください。chmod 600 を実行してください",
    ),
    (
        "cannot read key file as UTF-8",
        "鍵ファイルを UTF-8 として読み込めません",
    ),
    (
        "key file exceeds 1024 bytes",
        "鍵ファイルが1024バイトを超えています",
    ),
    (
        "key file must contain one hex or nsec secret key",
        "鍵ファイルには16進数または nsec の秘密鍵を1つ保存してください",
    ),
    (
        "key file contains an invalid secret scalar",
        "鍵ファイルの秘密鍵の値が無効です",
    ),
    (
        "configure between 1 and 16 relays",
        "リレーは1〜16個指定してください",
    ),
    (
        "each relay must be a ws:// or wss:// URL",
        "リレーには ws:// または wss:// の URL を指定してください",
    ),
    (
        "relay URLs require ws:// or wss://, a host, no credentials and no fragment",
        "リレー URL には ws:// または wss:// とホスト名が必要です。認証情報とフラグメントは指定できません",
    ),
    (
        "bunker must be a bunker:// hex signer public key with relay parameters and an optional secret",
        "bunker:// に署名者の16進数公開鍵、relay パラメーター、必要なら secret を指定してください",
    ),
    (
        "Cannot inspect key file; check that it exists and is readable.",
        "鍵ファイルを確認できません。存在と読み取り権限を確認してください。",
    ),
    (
        "Cannot open key file; check its permissions.",
        "鍵ファイルを開けません。権限を確認してください。",
    ),
    ("Inline video", "インライン動画"),
    ("Home", "ホーム"),
    ("Notifications", "通知"),
    ("Profile", "プロフィール"),
    ("Chat", "チャット"),
    (" · Loading…", " · 読み込み中…"),
    ("1 Home", "1 ホーム"),
    ("2 Notifications", "2 通知"),
    ("3 Profile", "3 プロフィール"),
    ("4 Chat", "4 チャット"),
    ("Actions", "操作一覧"),
    ("At most eight attachments", "添付は最大8件です"),
    (
        "Attach pictures (up to {}) or a video",
        "画像（最大 {} 枚）または動画を添付",
    ),
    ("Attach pictures (up to {})", "画像を添付（最大 {} 枚）"),
    (
        "Attachment alt text · tab next · shift+tab previous · ctrl+x remove · enter done",
        "添付の代替テキスト · tab 次 · shift+tab 前 · ctrl+x 除去 · enter 完了",
    ),
    (
        "Chat · m recipient · i message · ctrl+s send",
        "チャット · m 宛先 · i 入力 · ctrl+s 送信",
    ),
    ("Completed", "完了しました"),
    (
        "Confirm · y yes / n no · esc cancel",
        "確認 · y 実行 / n 中止 · esc 戻る",
    ),
    (
        "Content warning · V to open quote",
        "閲覧注意 · V で引用を開く",
    ),
    ("Content warning · enter", "閲覧注意文 · enter"),
    ("Content warning", "閲覧注意"),
    ("Copied note identifier", "ノートの識別子をコピーしました"),
    ("Deletion request", "削除要求"),
    (
        "Edit profile · tab field · ctrl+o picture · ctrl+s save",
        "プロフィール編集 · tab 項目 · ctrl+o 画像 · ctrl+s 保存",
    ),
    ("Follow / unfollow", "フォロー / 解除"),
    ("Following", "フォロー中"),
    (
        "Home / Notifications / Profile / Chat",
        "ホーム / 通知 / プロフィール / チャット",
    ),
    ("Like / undo", "リアクション / 取消"),
    ("Mute / unmute", "ミュート / 解除"),
    ("Muted", "ミュート"),
    ("New note", "新規ノート"),
    (
        "No notes. R refreshes.",
        "ノートはありません。R で再読み込み。",
    ),
    ("Pictures", "画像"),
    ("Private message · ctrl+s", "非公開メッセージ · ctrl+s"),
    ("Public report", "公開通報"),
    (
        "Publish this request? Relays decide what they honor.",
        "この要求を公開しますか？対応の判断はリレーによります。",
    ),
    ("Quote", "引用"),
    ("Reaction · enter", "リアクション · enter"),
    ("Recipient public key · enter", "宛先の公開鍵 · enter"),
    ("Remote signer authorization", "リモート署名者の認証"),
    ("Reply", "返信"),
    (
        "Report: reason comment · enter",
        "通報: 理由 コメント · enter",
    ),
    (
        "Repost (original unavailable)",
        "リポスト（元の投稿を取得できません）",
    ),
    ("Repost / undo", "リポスト / 取消"),
    ("Save attachments", "添付を保存"),
    (
        "Saved accounts · enter switch · a add · x remove",
        "保存済みアカウント · enter 切替 · a 追加 · x 削除",
    ),
    ("Sending…", "送信中…"),
    ("Sent", "送信しました"),
    (
        "Settings file could not be read; changes are not saved",
        "設定ファイルを読めないため変更は保存されません",
    ),
    ("Themes", "テーマ"),
    ("actions / accounts", "操作一覧 / アカウント"),
    (
        "attach / alt text (shift+tab previous) / remove attachment",
        "添付 / 代替テキスト（shift+tab 前） / 添付を除去",
    ),
    ("attachments", "添付"),
    ("author profile / back", "作者プロフィール / 戻る"),
    (
        "back to timeline from search results",
        "検索結果からタイムラインに戻る",
    ),
    ("choose a setting or theme", "設定やテーマを選択・決定"),
    ("clear line / cancel composer", "行頭まで削除 / 投稿を中止"),
    (
        "copy nostr:nevent identifier",
        "nostr:nevent 識別子をコピー",
    ),
    (
        "ctrl+s send   esc cancel   ctrl+o attach",
        "ctrl+s 送信   esc 中止   ctrl+o 添付",
    ),
    (
        "delete / follow / mute / public report (confirm)",
        "削除 / フォロー / ミュート / 公開通報（確認あり）",
    ),
    ("edit content warning", "閲覧注意文を編集"),
    (
        "edit own profile / reaction",
        "自分のプロフィール編集 / リアクション",
    ),
    ("enter opens the folder", "enter でフォルダーを開く"),
    ("first / last note", "最初 / 最後のノート"),
    ("help / close", "ヘルプ / 閉じる"),
    (
        "j k move   enter choose   esc close",
        "j k 移動   enter 選択   esc 閉じる",
    ),
    (
        "j k move   enter choose   x reset   esc close",
        "j k 移動   enter 選択   x 初期化   esc 閉じる",
    ),
    (
        "j k preview   enter apply   esc cancel",
        "j k プレビュー   enter 適用   esc 中止",
    ),
    ("j k scroll   esc close", "j k スクロール   esc 閉じる"),
    (
        "move five notes; more loads near the end",
        "5件移動・末尾近くで続きを取得",
    ),
    ("new note / reply", "新規ノート / 返信"),
    (
        "no folders, pictures, or videos here",
        "フォルダー・画像・動画はありません",
    ),
    ("no", "いいえ"),
    ("open pictures / video", "画像 / 動画を開く"),
    ("open quote", "引用を開く"),
    (
        "open thread / quoted note / back",
        "スレッド / 引用先 / 戻る",
    ),
    ("pictures", "画像"),
    (
        "pin search / select column / reorder",
        "検索を固定 / 列を選択 / 並べ替え",
    ),
    (
        "previous / next picture in viewer",
        "画像ビューアで前 / 次の画像",
    ),
    (
        "publish configured DM relay list (confirm)",
        "設定済みDMリレー一覧を公開（確認あり）",
    ),
    ("quote / reveal content warning", "引用 / 閲覧注意を開く"),
    ("reaction / deletion request", "リアクション / 取消要求"),
    ("relays", "リレー"),
    ("repost", "リポスト"),
    ("reset the selected setting", "選択中の設定を初期化"),
    ("save attachments / replay video", "添付を保存 / 動画を再生"),
    (
        "search / chat recipient / message",
        "検索 / チャット宛先 / 入力",
    ),
    (
        "send note / message; save profile",
        "投稿 / メッセージ送信・プロフィール保存",
    ),
    ("settings / themes", "設定 / テーマ"),
    ("yes", "はい"),
    ("▶ video · space to play", "▶ 動画 · space で再生"),
];
