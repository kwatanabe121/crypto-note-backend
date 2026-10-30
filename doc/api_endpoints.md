## 認証関連
|uri|method|description|request|response|
|-|-|-|-|-|
|/auth/signup/request|POST|サインアップ要求|メールアドレス|アドレス認証メールの送信|
|/auth/signup/get_email|GET|サインアップメールアドレス取得|認証リクエストトークン|メールアドレス|
|/auth/signup/verify_email|POST|メールアドレス認証|ユーザ情報|WebAuthnチャレンジ|
|/auth/signup/complete|POST|サインアップ完了|WebAuthnチャレンジへの応答、パスキー|ユーザセッショントークン|
|/auth/login/start|POST|ログイン開始|ユーザ識別子|WebAuthnチャレンジ|
|/auth/login/finish|POST|ログイン完了|WebAuthnチャレンジへの応答|ユーザセッショントークン|

## 保管庫関連
|uri|method|description|request|response|
|-|-|-|-|-|
|/vault|GET|保管庫内のディレクトリ構造を取得|保管庫ID or ノードID|ディレクトリ内のノード情報一覧|
|/vault|POST|保管庫作成|新規保管庫情報|作成された保管庫情報|
|/vault/node|GET|ノードの最新リビジョンの情報取得|ノードID|最新リビジョン情報|
|/vault/node|POST|ノード新規作成|新規ノード情報|ノード最新リビジョン情報|
|/vault/node/revisions|GET|ノードのリビジョン情報取得|ノードID|リビジョン情報一覧|
|/vault/node/revisions|POST|ノードリビジョン追加|新規リビジョン情報|ノード最新リビジョン情報|
|/vault/node/payload|GET|ノードの内容取得|ノードID、リビジョン番号、保管庫鍵ID|暗号化されたデータ|

