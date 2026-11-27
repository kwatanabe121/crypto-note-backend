# minoboxバックエンドリポジトリ
本リポジトリは個人開発プロジェクトminoboxのweb API開発のためのリポジトリです。
関連リポジトリは以下の通りです。
- バックエンド (本リポジトリ)
- [フロントエンド](https://github.com/kwatanabe121/crypto-note-frontend)

## minobox概要
minoboxはwebブラウザ上で動くE2EEメモアプリです。以下のような特徴があります。

- **E2EE、ゼロ知識アーキテクチャ**

  ゼロ知識アーキテクチャを採用しており、ユーザが作成した平文のメモデータは全てクライアント側で暗号化された上でサーバに送信、保存されるため、サーバ側は平文を知ることができません。暗号化鍵もクライアント側で別の鍵で暗号化(ラップ)した上でサーバに送信、保存されるため、サーバ側は生の鍵を知ることもできません。

- **パスキー認証**

  ユーザ認証方式はパスキー認証のみです。パスキーは通常のユーザ認証に加え、暗号鍵生成にも使用されます。パスキーからの鍵の生成にはWebAuthn PRF拡張を利用します。


### 暗号鍵管理方式
暗号鍵は他の暗号鍵によって暗号化(ラップ)され、サーバに保存されます。
保管庫鍵はユーザマスター鍵によってラップされ、さらにユーザマスター鍵はパスキーから導出された鍵暗号化鍵(KEK)によってラップされます。

```mermaid
flowchart LR
    subgraph Client ["クライアント側"]
        direction TB
        PRF["WebAuthn PRF出力"] -->|導出| KEK["鍵暗号化鍵 (KEK)"]

        UMK["ユーザマスター鍵"] -->|暗号化| UMKW["ラップ済みユーザマスター鍵"]
        KEK -.->|鍵として使用| UMKW

        VK["保管庫鍵"] -->|暗号化| VKW["ラップ済み保管庫鍵"]
        UMK -.->|鍵として使用| VKW

        P["メモデータ"] -->|暗号化| E["暗号文"]
        VK -.->|鍵として使用| E
    end

    subgraph Server ["サーバ側"]
        S[("DB / S3")]
    end

    UMKW -->|送信・保存| S
    VKW -->|送信・保存| S
    E -->|送信・保存| S
```

鍵取得の流れは上記のラップの流れの逆順をたどります。
ユーザログイン時にブラウザはパスキーのWebAuthn PRF出力から鍵暗号化鍵(KEK)を導出します。
KEKでユーザマスター鍵をアンラップし、ユーザマスター鍵で保管庫鍵をアンラップすることで、生の鍵を取得します。

それぞれの鍵の役割は以下の通りです。

- 保管庫鍵 (`vault_key`)

  ユーザが作成したメモデータは「保管庫」という単位で管理され、それぞれの保管庫にはその中のデータを暗号化/復号するための保管庫鍵が紐づいています。保管庫鍵は、保管庫へのアクセス権を持つユーザのユーザマスター鍵でラップされ、ユーザごとにサーバに保存されます。

  保管庫作成時に、後述する署名鍵とともにクライアント側で乱数によって生成されます。

- ユーザマスター鍵 (`user_master_key`)

  ユーザに紐づくマスターキーです。ユーザがアクセス権を持つ保管庫の鍵は、ユーザごとにそのユーザマスター鍵によってラップされてサーバに保存されます。

  ユーザ作成時にクライアント側で乱数によって生成されます。

- 鍵暗号化鍵 (key encryption key、`kek`、`passkey_key`)

  ラップされたユーザマスター鍵をアンラップするための鍵です。ログイン時にWebAuthn PRF出力から導出され、一連の鍵のアンラップの起点となる鍵です。


### 署名鍵の役割
保管庫には、データを暗号化するための鍵とセットで署名鍵が存在します。
保管庫を操作するAPIを呼び出すとき、クライアントは保管庫に紐づいた署名鍵で操作リクエストに署名をし、サーバはそれを公開鍵で検証してから操作を実行します。
署名鍵のシード値は保管庫鍵でラップされてサーバに保存されます。署名公開鍵はそのままの状態でサーバに保存されます。

```mermaid
sequenceDiagram
    Client ->> Client: メモデータの暗号化
    Client ->> Server: チャレンジ発行要求
    Server ->> Client: チャレンジ
    Client ->> Client: {チャレンジ、暗号化メモデータのハッシュ}に対する署名作成
    Client ->> Server: 暗号化メモデータ、署名
    Server ->> Server: 署名検証、保存
```


### 保管庫の構造
保管庫内のデータはフォルダ管理されます。
バックエンドのデータベース上では木構造で管理されます。
木の各ノードはファイルまたはフォルダに対応していて、フォルダには子ノードを紐づけることができます。

各ノードの中身はリビジョン管理されています。
ファイルやフォルダの情報を書き換える際、ノードの情報は上書きされずに新しいリビジョンが追加されます。
中身のデータはメタデータとコンテンツに分かれており、ファイル名などはメタデータ、メモデータの本体はコンテンツとして保存します。

メモデータの暗号化方式や暗号データの形式等は[フロントエンド側](https://github.com/kwatanabe121/crypto-note-frontend)で規定します。


### 未実装の機能
- 複数パスキーの登録
- ユーザ間での保管庫共有機能
- 鍵のローテーション機能



## バックエンド側の仕様
### 使用技術
- 言語: Rust
- フレームワーク: [axum](https://docs.rs/axum/latest/axum/)
- ORM: [toasty](https://docs.rs/toasty/latest/toasty/)
- DB: PostgreSQL
- ストレージ: AWS S3


### 暗号・署名アルゴリズム
- 暗号化鍵: AES-GCM
- 署名鍵: Ed25519


### バイナリ
- `crypto-note`

    APIサーバアプリケーション

- `cli`

    マイグレーション実行用

- `cleanup`

    S3クリーンアッププロセス(AWS Lambdaを使って起動)

- `invite`

    ユーザ登録の招待メール送信プロセス (AWS Lambdaを使って起動)



### PostgreSQLとS3の整合性
暗号化されたメモデータはS3に保存、それ以外のデータは暗号化メタデータを含みPostgreSQLに保存します。

DBトランザクション中にS3にアップロードされたデータは、トランザクションがロールバックされるとDBのレコードに紐づかなくなってしまいます。
そうしたデータを削除するため、S3にアップロードするデータの情報は別トランザクションにて`s3_upload_tasks`テーブルに登録しておき、ロールバックによってDBに紐づかなくなったS3データをDBで管理します。トランザクション内で`s3_upload_tasks`の該当レコードを削除するため、成功時はトランザクションがコミットされ`s3_upload_tasks`にはレコードは残りません。トランザクション中にエラーが発生してロールバックされると、DBに紐づかなくなったS3データの情報が`s3_upload_tasks`テーブルに残ります。
不要S3データは、APIサーバとは別のクリーンアッププロセスによって削除されます。

```mermaid
sequenceDiagram
    participant API-Server
    participant DB@{"type": "database"}
    participant S3
    participant Cleanup-Process

    API-Server ->> DB: s3_upload_tasksテーブルにINSERT
    API-Server ->> DB: トランザクション開始
    activate DB
    API-Server ->> DB: 新規リビジョン追加
    API-Server ->> S3: データアップロード
    API-Server ->> DB: s3_upload_tasksテーブルからレコードをDELETE
    API-Server ->> API-Server: エラー発生
    API-Server ->> DB: ロールバック
    deactivate DB
    Cleanup-Process ->> DB: s3_upload_tasksのレコード確認
    Cleanup-Process ->> S3: データ削除
```

データ削除リクエストについては、APIサーバは直接S3のデータは削除せず、DB上の`s3_deletion_tasks`テーブルに情報を記録するのみです。
こちらも別のクリーンアッププロセスが`s3_deletion_tasks`テーブルを参照しS3データを削除します。

```mermaid
sequenceDiagram
    participant API-Server
    participant DB@{"type": "database"}
    participant S3
    participant Cleanup-Process

    API-Server ->> DB: トランザクション開始
    activate DB
    API-Server ->> DB: ノード情報削除
    API-Server ->> DB: s3_deletion_tasksにINSERT
    API-Server ->> DB: トランザクションコミット
    deactivate DB
    Cleanup-Process ->> DB: s3_deletion_tasksのレコード確認
    Cleanup-Process ->> S3: データ削除
```


### ER図
```mermaid
erDiagram
    subgraph 認証関係
        users ||..o{ passkeys: ユーザは複数のパスキーを登録可能
        users ||..o{ user_master_keys: ユーザマスター鍵は複数作成可能
        user_master_keys ||..o{ user_master_key_wraps: ""
        passkeys ||..o{ user_master_key_wraps: ラップ
        user_sessions }o..|| passkeys: 複数のセッションを発行可能
        webauthn_requests
    end

    subgraph 保管庫関係
        vaults }o..|| users: ユーザは複数の保管庫を所有できる
        vault_keys }o..|| vaults: 保管庫には複数の保管庫鍵を登録可能
        vault_key_wraps }o..|| vault_keys: ""
        vault_key_wraps }o..|| user_master_keys: ラップ
        challenges
    end

    subgraph 保管庫内構造
        nodes }o..|| vaults: 保管庫には複数のノードが存在
        nodes }o..o| nodes: 親子関係
        node_revisions }o..|| nodes: ノードの改訂履歴
        metadata ||..|{ node_revisions: ""
        metadata_payloads }|..|| metadata: ""
        contents |o..|{ node_revisions: ""
        content_payloads }|..|| contents: ""
        metadata_payloads |o..|| vault_keys: 暗号化
        content_payloads |o..|| vault_keys: 暗号化
    end

    subgraph ストレージ関連
        s3_upload_tasks
        s3_deletion_tasks
    end
```


### ローカル開発環境
#### 初期設定
1. [localstack](https://www.localstack.cloud/)でユーザ登録をしてtokenを取得
1. `.devcontainer/.env`ファイルを作成し、`LOCALSTACK_AUTH_TOKEN`変数を設定
1. VSCodeのDevContainer拡張機能で`Open in Container`を実行 (これ以降の操作は全てコンテナ内のシェルで実行してください)
1. `.env_local`ファイルを参考にして`.env`ファイルをルートディレクトリに作成

    `MAIL_BACKEND`を`stdout`に設定すると、メール送信の代わりにメールの内容が標準出力に出力されます。
    その場合は`RESEND_API_KEY`、`MAIL_ADDRESS`、`TEST_MAIL_TO`、`SECRET_ARN_RESEND_API_KEY`は設定不要です。

1. [aws cli](https://aws.amazon.com/jp/cli/)をインストール
1. `.devcontainer/scripts/init_localstack.sh`でlocalstackの初期化処理を実行

    出力されたjsonから`DatabaseUrl`という名前のシークレットの`ARN`をコピーし、`.env`ファイルにて環境変数`SECRET_ARN_DATABASE_URL`として設定

1. [cargo lambda](https://www.cargo-lambda.info/)をインストール
1. `cargo run --bin cli -- migration apply`でマイグレーション実行

#### APIサーバ起動方法
1. `cargo run`でAPIサーバを起動

#### ユーザ登録方法
1. [フロントエンドリポジトリ](https://github.com/kwatanabe121/crypto-note-frontend)をクローンしてフロントエンド用のサーバをローカルで起動
1. 別シェルで`cargo lambda watch`を実行
1. `cargo lambda invoke invite --data-ascii '{"email": "test@test.com"}'`を実行して招待メールを送信
1. 受信したメール(`MAIL_BACKEND=stdout`の場合は`cargo lambda watch`実行中のシェルの標準出力)に記載されているサインアップURLにアクセスし、パスキーを作成

#### S3クリーンアップ方法
1. 別シェルで`cargo lambda watch`を実行
1. `cargo lambda invoke cleanup --data-ascii "{}"`を実行

#### マイグレーション関連コマンド
- `cargo run --bin cli -- migration apply`: マイグレーションを適用
- `cargo run --bin cli -- migration reset`: DBを初期化してマイグレーションをやり直す
- `cargo run --bin cli -- migration generate`: ソースコードのモデル定義を読み込んでマイグレーションファイルを生成
- `cargo run --bin cli -- migration drop`: マイグレーションファイルを削除

#### Resend設定方法
ResendのAPI_KEYを持っている場合は以下の設定を行うことで招待メール等を実際にメールとして送信することができます。

1. `.env`ファイルの中の`RESEND_API_KEY`、`MAIL_ADDRESS`、`TEST_MAIL_TO`を設定
1. ` aws --endpoint-url http://localstack:4566 --profile localstack secretsmanager create-secret --name ResendApiKey --secret-string "<APIキー>"`を実行してlocalstackのSecretsManagerにシークレットを作成

    出力されたjsonの中の`ARN`をコピーし、`.env`ファイルにて環境変数`SECRET_ARN_RESEND_API_KEY`として設定

