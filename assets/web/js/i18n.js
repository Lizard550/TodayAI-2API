const I18N = (() => {
  const LANGS = [
    ['en', 'English'],
    ['id', 'Bahasa Indonesia'],
    ['zh-CN', '简体中文'],
    ['zh-TW', '繁體中文'],
    ['pt-BR', 'Português (Brasil)'],
    ['ja', '日本語'],
    ['ko', '한국어'],
  ];

  const DICT = {
    id: {
      Keys: 'Kunci', Accounts: 'Akun', Chat: 'Chat', Logs: 'Log', Docs: 'Dokumentasi',
      Settings: 'Pengaturan', 'Bridge admin': 'Admin bridge',
      'API keys': 'Kunci API', Refresh: 'Muat ulang', 'New key': 'Kunci baru',
      'Tokens used': 'Token terpakai', Requests: 'Permintaan', 'Active keys': 'Kunci aktif',
      Plan: 'Paket', 'from the account': 'dari akun',
      All: 'Semua', Active: 'Aktif', Revoked: 'Dicabut', 'Search name or id': 'Cari nama atau id',
      Loading: 'Memuat', 'Could not load': 'Gagal memuat', 'Try again': 'Coba lagi',
      'No keys yet': 'Belum ada kunci',
      'Create your first key to start routing traffic.': 'Buat kunci pertama untuk mulai mengarahkan lalu lintas.',
      tokens: 'token', requests: 'permintaan', 'no rate limit': 'tanpa batas laju', resets: 'reset',
      Session: 'Sesi', 'Session and runtime': 'Sesi dan runtime', 'Admin key': 'Kunci admin',
      'Kept in sessionStorage for this tab only': 'Disimpan di sessionStorage hanya untuk tab ini',
      active: 'aktif', 'not set': 'belum diatur', Origin: 'Origin',
      'Requests stay on the same origin': 'Permintaan tetap di origin yang sama',
      'Sessions currently in the pool': 'Sesi yang ada di pool',
      Models: 'Model', 'Reported by the account': 'Dilaporkan oleh akun', Endpoints: 'Endpoint',
      General: 'Umum', Appearance: 'Tampilan', Language: 'Bahasa', Light: 'Terang', Dark: 'Gelap',
      'Interface theme': 'Tema antarmuka',
      'Select the display theme of the application.': 'Pilih tema tampilan aplikasi.',
      'Interface language. Applies right away.': 'Bahasa antarmuka. Langsung diterapkan.',
      'New api key': 'Kunci API baru', Name: 'Nama', 'Token quota': 'Kuota token',
      'Request quota': 'Kuota permintaan', 'Requests per minute': 'Permintaan per menit',
      'Quota window': 'Periode kuota', Cancel: 'Batal', Create: 'Buat', Done: 'Selesai',
      unlimited: 'tanpa batas', never: 'tidak pernah', daily: 'harian', weekly: 'mingguan', monthly: 'bulanan',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        'Kosongkan kuota untuk tanpa batas. Akhiran K, M dan B diterima.',
      'New chat': 'Chat baru', 'Message the bridge': 'Kirim pesan ke bridge', Send: 'Kirim',
      Stop: 'Hentikan', 'Attach a file': 'Lampirkan berkas',
      'Enter sends, Shift and Enter makes a new line.': 'Enter mengirim, Shift dan Enter membuat baris baru.',
      'No messages yet. Pick a model and say something.': 'Belum ada pesan. Pilih model lalu mulai bicara.',
      'Request log': 'Log permintaan', time: 'waktu', route: 'rute', status: 'status', ms: 'ms', source: 'sumber',
      'No requests in range': 'Tidak ada permintaan pada rentang ini',
      Run: 'Jalankan', Copy: 'Salin', Request: 'Permintaan', Response: 'Respons', Running: 'Berjalan',
      'Example response': 'Contoh respons',
      'Google accounts in the pool': 'Akun Google di pool', 'Start a login': 'Mulai login',
      'No accounts yet': 'Belum ada akun', ready: 'siap', 'cooling down': 'jeda', Remove: 'Hapus',
      'Add account': 'Tambah akun', 'Finish login': 'Selesaikan login', Verify: 'Verifikasi',
      'Account pool': 'Pool akun', Sessions: 'Sesi', Pool: 'Pool', Lock: 'Kunci', Search: 'Cari',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        'Setiap rute dengan uji langsung. Salin curl atau tekan Jalankan dan baca respons aslinya di sini.',
    },
    'zh-CN': {
      Keys: '密钥', Accounts: '账号', Chat: '对话', Logs: '日志', Docs: '文档',
      Settings: '设置', 'Bridge admin': 'Bridge 管理',
      'API keys': 'API 密钥', Refresh: '刷新', 'New key': '新建密钥',
      'Tokens used': '已用 Token', Requests: '请求', 'Active keys': '有效密钥',
      Plan: '套餐', 'from the account': '来自账号',
      All: '全部', Active: '有效', Revoked: '已撤销', 'Search name or id': '搜索名称或 ID',
      Loading: '加载中', 'Could not load': '加载失败', 'Try again': '重试',
      'No keys yet': '还没有密钥',
      'Create your first key to start routing traffic.': '创建第一个密钥即可开始转发流量。',
      tokens: 'token', requests: '请求', 'no rate limit': '无速率限制', resets: '重置',
      Session: '会话', 'Session and runtime': '会话与运行时', 'Admin key': '管理员密钥',
      'Kept in sessionStorage for this tab only': '仅保存在此标签页的 sessionStorage',
      active: '已启用', 'not set': '未设置', Origin: '来源',
      'Requests stay on the same origin': '请求保持同源',
      'Sessions currently in the pool': '当前池中的会话',
      Models: '模型', 'Reported by the account': '由账号上报', Endpoints: '接口',
      General: '通用', Appearance: '外观', Language: '语言', Light: '浅色', Dark: '深色',
      'Interface theme': '界面主题',
      'Select the display theme of the application.': '选择应用程序的显示主题。',
      'Interface language. Applies right away.': '界面语言，立即生效。',
      'New api key': '新建 API 密钥', Name: '名称', 'Token quota': 'Token 配额',
      'Request quota': '请求配额', 'Requests per minute': '每分钟请求数',
      'Quota window': '配额周期', Cancel: '取消', Create: '创建', Done: '完成',
      unlimited: '不限', never: '永不', daily: '每天', weekly: '每周', monthly: '每月',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        '配额留空表示不限。支持后缀 K、M 和 B。',
      'New chat': '新对话', 'Message the bridge': '给 bridge 发消息', Send: '发送',
      Stop: '停止', 'Attach a file': '添加附件',
      'Enter sends, Shift and Enter makes a new line.': 'Enter 发送，Shift 加 Enter 换行。',
      'No messages yet. Pick a model and say something.': '还没有消息。选择模型后开始对话。',
      'Request log': '请求日志', time: '时间', route: '路由', status: '状态', ms: '毫秒', source: '来源',
      'No requests in range': '该时间段没有请求',
      Run: '运行', Copy: '复制', Request: '请求', Response: '响应', Running: '运行中',
      'Example response': '示例响应',
      'Google accounts in the pool': '池中的 Google 账号', 'Start a login': '开始登录',
      'No accounts yet': '还没有账号', ready: '就绪', 'cooling down': '冷却中', Remove: '移除',
      'Add account': '添加账号', 'Finish login': '完成登录', Verify: '验证',
      'Account pool': '账号池', Sessions: '会话', Pool: '池', Lock: '锁定', Search: '搜索',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        '每条路由都可实时运行。复制 curl 或点击运行，在这里查看真实响应。',
    },
    'zh-TW': {
      Keys: '金鑰', Accounts: '帳號', Chat: '對話', Logs: '日誌', Docs: '文件',
      Settings: '設定', 'Bridge admin': 'Bridge 管理',
      'API keys': 'API 金鑰', Refresh: '重新整理', 'New key': '新增金鑰',
      'Tokens used': '已用 Token', Requests: '請求', 'Active keys': '有效金鑰',
      Plan: '方案', 'from the account': '來自帳號',
      All: '全部', Active: '有效', Revoked: '已撤銷', 'Search name or id': '搜尋名稱或 ID',
      Loading: '載入中', 'Could not load': '載入失敗', 'Try again': '重試',
      'No keys yet': '還沒有金鑰',
      'Create your first key to start routing traffic.': '建立第一個金鑰即可開始轉送流量。',
      tokens: 'token', requests: '請求', 'no rate limit': '無速率限制', resets: '重置',
      Session: '工作階段', 'Session and runtime': '工作階段與執行環境', 'Admin key': '管理員金鑰',
      'Kept in sessionStorage for this tab only': '僅保存在此分頁的 sessionStorage',
      active: '已啟用', 'not set': '未設定', Origin: '來源',
      'Requests stay on the same origin': '請求維持同源',
      'Sessions currently in the pool': '目前集區中的工作階段',
      Models: '模型', 'Reported by the account': '由帳號回報', Endpoints: '端點',
      General: '一般', Appearance: '外觀', Language: '語言', Light: '淺色', Dark: '深色',
      'Interface theme': '介面主題',
      'Select the display theme of the application.': '選擇應用程式的顯示主題。',
      'Interface language. Applies right away.': '介面語言，立即生效。',
      'New api key': '新增 API 金鑰', Name: '名稱', 'Token quota': 'Token 配額',
      'Request quota': '請求配額', 'Requests per minute': '每分鐘請求數',
      'Quota window': '配額週期', Cancel: '取消', Create: '建立', Done: '完成',
      unlimited: '不限', never: '永不', daily: '每天', weekly: '每週', monthly: '每月',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        '配額留空表示不限。支援後綴 K、M 和 B。',
      'New chat': '新對話', 'Message the bridge': '傳訊息給 bridge', Send: '傳送',
      Stop: '停止', 'Attach a file': '加入附件',
      'Enter sends, Shift and Enter makes a new line.': 'Enter 傳送，Shift 加 Enter 換行。',
      'No messages yet. Pick a model and say something.': '還沒有訊息。選擇模型後開始對話。',
      'Request log': '請求日誌', time: '時間', route: '路由', status: '狀態', ms: '毫秒', source: '來源',
      'No requests in range': '此區間沒有請求',
      Run: '執行', Copy: '複製', Request: '請求', Response: '回應', Running: '執行中',
      'Example response': '範例回應',
      'Google accounts in the pool': '集區中的 Google 帳號', 'Start a login': '開始登入',
      'No accounts yet': '還沒有帳號', ready: '就緒', 'cooling down': '冷卻中', Remove: '移除',
      'Add account': '新增帳號', 'Finish login': '完成登入', Verify: '驗證',
      'Account pool': '帳號集區', Sessions: '工作階段', Pool: '集區', Lock: '鎖定', Search: '搜尋',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        '每條路由都可即時執行。複製 curl 或按執行，在這裡查看真實回應。',
    },
    'pt-BR': {
      Keys: 'Chaves', Accounts: 'Contas', Chat: 'Chat', Logs: 'Registros', Docs: 'Documentação',
      Settings: 'Ajustes', 'Bridge admin': 'Admin do bridge',
      'API keys': 'Chaves de API', Refresh: 'Atualizar', 'New key': 'Nova chave',
      'Tokens used': 'Tokens usados', Requests: 'Requisições', 'Active keys': 'Chaves ativas',
      Plan: 'Plano', 'from the account': 'da conta',
      All: 'Todas', Active: 'Ativas', Revoked: 'Revogadas', 'Search name or id': 'Buscar nome ou id',
      Loading: 'Carregando', 'Could not load': 'Falha ao carregar', 'Try again': 'Tentar de novo',
      'No keys yet': 'Nenhuma chave ainda',
      'Create your first key to start routing traffic.': 'Crie a primeira chave para começar a rotear tráfego.',
      tokens: 'tokens', requests: 'requisições', 'no rate limit': 'sem limite de taxa', resets: 'reinicia',
      Session: 'Sessão', 'Session and runtime': 'Sessão e runtime', 'Admin key': 'Chave de admin',
      'Kept in sessionStorage for this tab only': 'Mantida no sessionStorage apenas nesta aba',
      active: 'ativa', 'not set': 'não definida', Origin: 'Origem',
      'Requests stay on the same origin': 'As requisições ficam na mesma origem',
      'Sessions currently in the pool': 'Sessões atualmente no pool',
      Models: 'Modelos', 'Reported by the account': 'Informado pela conta', Endpoints: 'Endpoints',
      General: 'Geral', Appearance: 'Aparência', Language: 'Idioma', Light: 'Claro', Dark: 'Escuro',
      'Interface theme': 'Tema da interface',
      'Select the display theme of the application.': 'Selecione o tema de exibição do aplicativo.',
      'Interface language. Applies right away.': 'Idioma da interface. Aplicado na hora.',
      'New api key': 'Nova chave de API', Name: 'Nome', 'Token quota': 'Cota de tokens',
      'Request quota': 'Cota de requisições', 'Requests per minute': 'Requisições por minuto',
      'Quota window': 'Janela da cota', Cancel: 'Cancelar', Create: 'Criar', Done: 'Concluir',
      unlimited: 'ilimitado', never: 'nunca', daily: 'diária', weekly: 'semanal', monthly: 'mensal',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        'Deixe a cota vazia para ilimitado. Sufixos K, M e B são aceitos.',
      'New chat': 'Novo chat', 'Message the bridge': 'Mensagem para o bridge', Send: 'Enviar',
      Stop: 'Parar', 'Attach a file': 'Anexar arquivo',
      'Enter sends, Shift and Enter makes a new line.': 'Enter envia, Shift e Enter cria nova linha.',
      'No messages yet. Pick a model and say something.': 'Nenhuma mensagem ainda. Escolha um modelo e escreva.',
      'Request log': 'Registro de requisições', time: 'hora', route: 'rota', status: 'status', ms: 'ms', source: 'origem',
      'No requests in range': 'Nenhuma requisição no período',
      Run: 'Executar', Copy: 'Copiar', Request: 'Requisição', Response: 'Resposta', Running: 'Executando',
      'Example response': 'Resposta de exemplo',
      'Google accounts in the pool': 'Contas Google no pool', 'Start a login': 'Iniciar login',
      'No accounts yet': 'Nenhuma conta ainda', ready: 'pronta', 'cooling down': 'em espera', Remove: 'Remover',
      'Add account': 'Adicionar conta', 'Finish login': 'Concluir login', Verify: 'Verificar',
      'Account pool': 'Pool de contas', Sessions: 'Sessões', Pool: 'Pool', Lock: 'Bloquear', Search: 'Buscar',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        'Cada rota com execução ao vivo. Copie um curl ou pressione Executar e veja a resposta real aqui.',
    },
    ja: {
      Keys: 'キー', Accounts: 'アカウント', Chat: 'チャット', Logs: 'ログ', Docs: 'ドキュメント',
      Settings: '設定', 'Bridge admin': 'Bridge 管理',
      'API keys': 'API キー', Refresh: '更新', 'New key': '新しいキー',
      'Tokens used': '使用トークン', Requests: 'リクエスト', 'Active keys': '有効なキー',
      Plan: 'プラン', 'from the account': 'アカウントから',
      All: 'すべて', Active: '有効', Revoked: '無効', 'Search name or id': '名前または ID を検索',
      Loading: '読み込み中', 'Could not load': '読み込めません', 'Try again': '再試行',
      'No keys yet': 'キーがありません',
      'Create your first key to start routing traffic.': '最初のキーを作成してトラフィックの転送を始めましょう。',
      tokens: 'トークン', requests: 'リクエスト', 'no rate limit': 'レート制限なし', resets: 'リセット',
      Session: 'セッション', 'Session and runtime': 'セッションとランタイム', 'Admin key': '管理者キー',
      'Kept in sessionStorage for this tab only': 'このタブの sessionStorage にのみ保存',
      active: '有効', 'not set': '未設定', Origin: 'オリジン',
      'Requests stay on the same origin': 'リクエストは同一オリジンに留まります',
      'Sessions currently in the pool': '現在プール内のセッション',
      Models: 'モデル', 'Reported by the account': 'アカウントからの報告', Endpoints: 'エンドポイント',
      General: '一般', Appearance: '外観', Language: '言語', Light: 'ライト', Dark: 'ダーク',
      'Interface theme': 'インターフェースのテーマ',
      'Select the display theme of the application.': 'アプリの表示テーマを選択します。',
      'Interface language. Applies right away.': 'インターフェースの言語です。すぐに反映されます。',
      'New api key': '新しい API キー', Name: '名前', 'Token quota': 'トークン上限',
      'Request quota': 'リクエスト上限', 'Requests per minute': '1 分あたりのリクエスト',
      'Quota window': '上限の期間', Cancel: 'キャンセル', Create: '作成', Done: '完了',
      unlimited: '無制限', never: 'なし', daily: '毎日', weekly: '毎週', monthly: '毎月',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        '上限を空欄にすると無制限です。K、M、B の接尾辞が使えます。',
      'New chat': '新しいチャット', 'Message the bridge': 'bridge にメッセージ', Send: '送信',
      Stop: '停止', 'Attach a file': 'ファイルを添付',
      'Enter sends, Shift and Enter makes a new line.': 'Enter で送信、Shift + Enter で改行します。',
      'No messages yet. Pick a model and say something.': 'まだメッセージはありません。モデルを選んで話しかけてください。',
      'Request log': 'リクエストログ', time: '時刻', route: 'ルート', status: 'ステータス', ms: 'ms', source: '送信元',
      'No requests in range': 'この期間にリクエストはありません',
      Run: '実行', Copy: 'コピー', Request: 'リクエスト', Response: 'レスポンス', Running: '実行中',
      'Example response': 'レスポンス例',
      'Google accounts in the pool': 'プール内の Google アカウント', 'Start a login': 'ログインを開始',
      'No accounts yet': 'アカウントがありません', ready: '準備完了', 'cooling down': '待機中', Remove: '削除',
      'Add account': 'アカウントを追加', 'Finish login': 'ログインを完了', Verify: '確認',
      'Account pool': 'アカウントプール', Sessions: 'セッション', Pool: 'プール', Lock: 'ロック', Search: '検索',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        'すべてのルートをその場で実行できます。curl をコピーするか実行を押して、実際のレスポンスを確認してください。',
    },
    ko: {
      Keys: '키', Accounts: '계정', Chat: '채팅', Logs: '로그', Docs: '문서',
      Settings: '설정', 'Bridge admin': 'Bridge 관리',
      'API keys': 'API 키', Refresh: '새로고침', 'New key': '새 키',
      'Tokens used': '사용 토큰', Requests: '요청', 'Active keys': '활성 키',
      Plan: '플랜', 'from the account': '계정 기준',
      All: '전체', Active: '활성', Revoked: '해제됨', 'Search name or id': '이름 또는 ID 검색',
      Loading: '불러오는 중', 'Could not load': '불러올 수 없음', 'Try again': '다시 시도',
      'No keys yet': '키가 없습니다',
      'Create your first key to start routing traffic.': '첫 키를 만들어 트래픽 라우팅을 시작하세요.',
      tokens: '토큰', requests: '요청', 'no rate limit': '속도 제한 없음', resets: '재설정',
      Session: '세션', 'Session and runtime': '세션 및 런타임', 'Admin key': '관리자 키',
      'Kept in sessionStorage for this tab only': '이 탭의 sessionStorage에만 보관됩니다',
      active: '활성', 'not set': '설정 안 됨', Origin: '출처',
      'Requests stay on the same origin': '요청은 같은 출처에 머뭅니다',
      'Sessions currently in the pool': '현재 풀에 있는 세션',
      Models: '모델', 'Reported by the account': '계정이 보고한 값', Endpoints: '엔드포인트',
      General: '일반', Appearance: '화면 표시', Language: '언어', Light: '라이트', Dark: '다크',
      'Interface theme': '인터페이스 테마',
      'Select the display theme of the application.': '앱의 표시 테마를 선택하세요.',
      'Interface language. Applies right away.': '인터페이스 언어입니다. 즉시 적용됩니다.',
      'New api key': '새 API 키', Name: '이름', 'Token quota': '토큰 할당량',
      'Request quota': '요청 할당량', 'Requests per minute': '분당 요청 수',
      'Quota window': '할당량 기간', Cancel: '취소', Create: '만들기', Done: '완료',
      unlimited: '무제한', never: '사용 안 함', daily: '매일', weekly: '매주', monthly: '매월',
      'Leave a quota empty for no limit. Suffixes K, M and B are accepted.':
        '할당량을 비우면 무제한입니다. K, M, B 접미사를 사용할 수 있습니다.',
      'New chat': '새 채팅', 'Message the bridge': 'bridge에 메시지 보내기', Send: '보내기',
      Stop: '중지', 'Attach a file': '파일 첨부',
      'Enter sends, Shift and Enter makes a new line.': 'Enter로 전송, Shift+Enter로 줄바꿈합니다.',
      'No messages yet. Pick a model and say something.': '아직 메시지가 없습니다. 모델을 고르고 말을 걸어보세요.',
      'Request log': '요청 로그', time: '시간', route: '경로', status: '상태', ms: 'ms', source: '출처',
      'No requests in range': '이 구간에 요청이 없습니다',
      Run: '실행', Copy: '복사', Request: '요청', Response: '응답', Running: '실행 중',
      'Example response': '예시 응답',
      'Google accounts in the pool': '풀의 Google 계정', 'Start a login': '로그인 시작',
      'No accounts yet': '계정이 없습니다', ready: '준비됨', 'cooling down': '대기 중', Remove: '제거',
      'Add account': '계정 추가', 'Finish login': '로그인 완료', Verify: '확인',
      'Account pool': '계정 풀', Sessions: '세션', Pool: '풀', Lock: '잠금', Search: '검색',
      'Every route with a live run. Copy a curl or press Run and read the real response here.':
        '모든 경로를 즉시 실행할 수 있습니다. curl을 복사하거나 실행을 눌러 실제 응답을 확인하세요.',
    },
  };

  const PATTERNS = {
    id: [
      [/^(\d+) of (\d+) shown$/, '$1 dari $2 ditampilkan'],
      [/^(\d+) keys tracked$/, '$1 kunci dipantau'],
      [/^(\d+) avg$/, 'rata-rata $1'],
      [/^(\d+) revoked$/, '$1 dicabut'],
      [/^resets (.+)$/, 'reset $1'],
      [/^(\d+) sessions$/, '$1 sesi'],
    ],
    'zh-CN': [
      [/^(\d+) of (\d+) shown$/, '显示 $1 / $2'],
      [/^(\d+) keys tracked$/, '跟踪 $1 个密钥'],
      [/^(\d+) avg$/, '平均 $1'],
      [/^(\d+) revoked$/, '$1 个已撤销'],
      [/^resets (.+)$/, '重置 $1'],
      [/^(\d+) sessions$/, '$1 个会话'],
    ],
    'zh-TW': [
      [/^(\d+) of (\d+) shown$/, '顯示 $1 / $2'],
      [/^(\d+) keys tracked$/, '追蹤 $1 個金鑰'],
      [/^(\d+) avg$/, '平均 $1'],
      [/^(\d+) revoked$/, '$1 個已撤銷'],
      [/^resets (.+)$/, '重置 $1'],
      [/^(\d+) sessions$/, '$1 個工作階段'],
    ],
    'pt-BR': [
      [/^(\d+) of (\d+) shown$/, '$1 de $2 exibidas'],
      [/^(\d+) keys tracked$/, '$1 chaves monitoradas'],
      [/^(\d+) avg$/, 'média $1'],
      [/^(\d+) revoked$/, '$1 revogadas'],
      [/^resets (.+)$/, 'reinicia $1'],
      [/^(\d+) sessions$/, '$1 sessões'],
    ],
    ja: [
      [/^(\d+) of (\d+) shown$/, '$1 / $2 件を表示'],
      [/^(\d+) keys tracked$/, '$1 件のキーを追跡'],
      [/^(\d+) avg$/, '平均 $1'],
      [/^(\d+) revoked$/, '$1 件が無効'],
      [/^resets (.+)$/, '$1 にリセット'],
      [/^(\d+) sessions$/, '$1 セッション'],
    ],
    ko: [
      [/^(\d+) of (\d+) shown$/, '$1 / $2 표시'],
      [/^(\d+) keys tracked$/, '$1개 키 추적'],
      [/^(\d+) avg$/, '평균 $1'],
      [/^(\d+) revoked$/, '$1개 해제됨'],
      [/^resets (.+)$/, '$1에 재설정'],
      [/^(\d+) sessions$/, '$1개 세션'],
    ],
  };

  const EXTRA = {
    id: {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        'Bicara ke bridge seperti klienmu. Akun sama, model sama, batas sama.',
      'Google accounts in the pool': 'Akun Google di pool',
      'Sign in with Google': 'Masuk dengan Google',
      'Paste the code Google gave you': 'Tempel kode dari Google',
    },
    'zh-CN': {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        '像你的客户端一样与 bridge 对话。相同账号、相同模型、相同限制。',
      'Sign in with Google': '使用 Google 登录',
      'Paste the code Google gave you': '粘贴 Google 提供的验证码',
    },
    'zh-TW': {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        '像你的客戶端一樣與 bridge 對話。相同帳號、相同模型、相同限制。',
      'Sign in with Google': '使用 Google 登入',
      'Paste the code Google gave you': '貼上 Google 提供的驗證碼',
    },
    'pt-BR': {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        'Fale com o bridge como seu cliente faria. Mesmas contas, mesmos modelos, mesmos limites.',
      'Sign in with Google': 'Entrar com Google',
      'Paste the code Google gave you': 'Cole o código que o Google forneceu',
    },
    ja: {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        'クライアントと同じように bridge と会話できます。同じアカウント、同じモデル、同じ上限。',
      'Sign in with Google': 'Google でログイン',
      'Paste the code Google gave you': 'Google が発行したコードを貼り付け',
    },
    ko: {
      'Talk to the bridge the way your client does. Same accounts, same models, same limits.':
        '클라이언트와 같은 방식으로 bridge와 대화하세요. 같은 계정, 같은 모델, 같은 한도.',
      'Sign in with Google': 'Google로 로그인',
      'Paste the code Google gave you': 'Google이 준 코드를 붙여넣기',
    },
  };

  const EXTRA_RULES = {
    id: [
      [/^(\d+) of (\d+) usable$/, '$1 dari $2 siap dipakai'],
      [/^([\d.,]+K?) avg$/, 'rata-rata $1'],
      [/ - no rate limit/, ' - tanpa batas laju'],
      [/ - resets /, ' - reset '],
    ],
    'zh-CN': [
      [/^(\d+) of (\d+) usable$/, '$2 个中 $1 个可用'],
      [/^([\d.,]+K?) avg$/, '平均 $1'],
      [/ - no rate limit/, ' - 无速率限制'],
      [/ - resets /, ' - 重置 '],
    ],
    'zh-TW': [
      [/^(\d+) of (\d+) usable$/, '$2 個中 $1 個可用'],
      [/^([\d.,]+K?) avg$/, '平均 $1'],
      [/ - no rate limit/, ' - 無速率限制'],
      [/ - resets /, ' - 重置 '],
    ],
    'pt-BR': [
      [/^(\d+) of (\d+) usable$/, '$1 de $2 disponíveis'],
      [/^([\d.,]+K?) avg$/, 'média $1'],
      [/ - no rate limit/, ' - sem limite de taxa'],
      [/ - resets /, ' - reinicia '],
    ],
    ja: [
      [/^(\d+) of (\d+) usable$/, '$2 件中 $1 件が利用可能'],
      [/^([\d.,]+K?) avg$/, '平均 $1'],
      [/ - no rate limit/, ' - レート制限なし'],
      [/ - resets /, ' - リセット '],
    ],
    ko: [
      [/^(\d+) of (\d+) usable$/, '$2개 중 $1개 사용 가능'],
      [/^([\d.,]+K?) avg$/, '평균 $1'],
      [/ - no rate limit/, ' - 속도 제한 없음'],
      [/ - resets /, ' - 재설정 '],
    ],
  };

  Object.keys(EXTRA).forEach((code) => {
    DICT[code] = Object.assign(DICT[code] || {}, EXTRA[code]);
  });
  Object.keys(EXTRA_RULES).forEach((code) => {
    PATTERNS[code] = (PATTERNS[code] || []).concat(EXTRA_RULES[code]);
  });

  const EXTRA2 = {
    id: {
      'Sessions in the pool': 'Sesi di dalam pool',
      'Google login': 'Login Google',
      'Email code': 'Kode email',
      'Loaded sessions': 'Sesi termuat',
      loading: 'memuat',
      'Open a link': 'Buka tautan',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        'Buka tautan, selesaikan layar izin Google, lalu tempel tautan callback yang dibuka browser. Bridge menukar kode itu menjadi token.',
      'Open link': 'Buka tautan',
      'No session yet. Add one with the email code or a pasted cookie.':
        'Belum ada sesi. Tambahkan lewat kode email atau cookie yang ditempel.',
      'Remove account': 'Hapus akun',
      'Remove this session': 'Hapus sesi ini',
      'The bridge rewrites data.txt and drops this session.':
        'Bridge menulis ulang data.txt dan membuang sesi ini.',
      'Reading the last calls': 'Membaca panggilan terakhir',
      Clear: 'Bersihkan',
      'Live trail': 'Jejak langsung',
      'Filter by key, route, model, ip': 'Saring menurut kunci, rute, model, ip',
      'Filter log': 'Saring log',
      to: 'sampai',
      Apply: 'Terapkan',
      key: 'kunci',
      model: 'model',
      'Admin access': 'Akses admin',
      'Enter the admin key to manage this bridge.': 'Masukkan kunci admin untuk mengelola bridge ini.',
      'paste your key': 'tempel kunci kamu',
      Unlock: 'Buka',
      'Kept in this tab only': 'Hanya di tab ini',
      'Calls to the bridge will appear here.': 'Panggilan ke bridge akan muncul di sini.',
      'Nothing yet': 'Belum ada apa-apa',
      'No match': 'Tidak ada yang cocok',
      Delete: 'Hapus',
      'Delete key': 'Hapus kunci',
      'Delete this key': 'Hapus kunci ini',
      'Reset counters': 'Reset penghitung',
      'Add tokens': 'Tambah token',
      Amount: 'Jumlah',
      'Code from the email': 'Kode dari email',
      Email: 'Email',
      'Email code login': 'Login kode email',
      Copied: 'Tersalin',
      Checking: 'Memeriksa',
      Creating: 'Membuat',
      'Counters are back to zero': 'Penghitung kembali ke nol',
      'Key deleted': 'Kunci dihapus',
      'Key ready': 'Kunci siap',
      'Log cleared': 'Log dibersihkan',
      'Quota updated': 'Kuota diperbarui',
      Pasted: 'Ditempel',
      Remove: 'Hapus',
      'Close menu': 'Tutup menu',
      'Open menu': 'Buka menu',
      Escape: 'Esc',
      'Enter a key first.': 'Masukkan kunci dulu.',
      'Paste the code first': 'Tempel kodenya dulu',
      'Network unreachable. Check the bridge is running.':
        'Jaringan tidak terjangkau. Pastikan bridge berjalan.',
    },
    'zh-CN': {
      'Sessions in the pool': '池中的会话',
      'Google login': 'Google 登录',
      'Email code': '邮箱验证码',
      'Loaded sessions': '已加载会话',
      loading: '加载中',
      'Open a link': '打开链接',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        '打开链接，完成 Google 授权页面，然后粘贴浏览器最终跳转的回调链接。Bridge 会用该代码换取令牌。',
      'Open link': '打开链接',
      'No session yet. Add one with the email code or a pasted cookie.':
        '还没有会话。用邮箱验证码或粘贴 cookie 添加一个。',
      'Remove account': '移除账号',
      'Remove this session': '移除此会话',
      'The bridge rewrites data.txt and drops this session.': 'Bridge 会重写 data.txt 并移除该会话。',
      'Reading the last calls': '正在读取最近的调用',
      Clear: '清空',
      'Live trail': '实时轨迹',
      'Filter by key, route, model, ip': '按密钥、路由、模型、IP 筛选',
      'Filter log': '筛选日志',
      to: '至',
      Apply: '应用',
      key: '密钥',
      model: '模型',
      'Admin access': '管理员访问',
      'Enter the admin key to manage this bridge.': '输入管理员密钥以管理此 bridge。',
      'paste your key': '粘贴你的密钥',
      Unlock: '解锁',
      'Kept in this tab only': '仅保留在此标签页',
      'Calls to the bridge will appear here.': '对 bridge 的调用会显示在这里。',
      'Nothing yet': '暂无内容',
      'No match': '没有匹配项',
      Delete: '删除',
      'Delete key': '删除密钥',
      'Delete this key': '删除此密钥',
      'Reset counters': '重置计数',
      'Add tokens': '增加 Token',
      Amount: '数量',
      'Code from the email': '邮件中的验证码',
      Email: '邮箱',
      'Email code login': '邮箱验证码登录',
      Copied: '已复制',
      Checking: '检查中',
      Creating: '创建中',
      'Counters are back to zero': '计数已归零',
      'Key deleted': '密钥已删除',
      'Key ready': '密钥已就绪',
      'Log cleared': '日志已清空',
      'Quota updated': '配额已更新',
      Pasted: '已粘贴',
      Remove: '移除',
      'Close menu': '关闭菜单',
      'Open menu': '打开菜单',
      Escape: 'Esc',
      'Enter a key first.': '请先输入密钥。',
      'Paste the code first': '请先粘贴验证码',
      'Network unreachable. Check the bridge is running.': '网络不可达。请确认 bridge 正在运行。',
    },
    'zh-TW': {
      'Sessions in the pool': '集區中的工作階段',
      'Google login': 'Google 登入',
      'Email code': '電子郵件驗證碼',
      'Loaded sessions': '已載入工作階段',
      loading: '載入中',
      'Open a link': '開啟連結',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        '開啟連結，完成 Google 授權頁面，然後貼上瀏覽器最後跳轉的回呼連結。Bridge 會用該代碼換取權杖。',
      'Open link': '開啟連結',
      'No session yet. Add one with the email code or a pasted cookie.':
        '還沒有工作階段。用電子郵件驗證碼或貼上的 cookie 新增一個。',
      'Remove account': '移除帳號',
      'Remove this session': '移除此工作階段',
      'The bridge rewrites data.txt and drops this session.': 'Bridge 會重寫 data.txt 並移除該工作階段。',
      'Reading the last calls': '正在讀取最近的呼叫',
      Clear: '清空',
      'Live trail': '即時軌跡',
      'Filter by key, route, model, ip': '依金鑰、路由、模型、IP 篩選',
      'Filter log': '篩選日誌',
      to: '至',
      Apply: '套用',
      key: '金鑰',
      model: '模型',
      'Admin access': '管理員存取',
      'Enter the admin key to manage this bridge.': '輸入管理員金鑰以管理此 bridge。',
      'paste your key': '貼上你的金鑰',
      Unlock: '解鎖',
      'Kept in this tab only': '僅保留在此分頁',
      'Calls to the bridge will appear here.': '對 bridge 的呼叫會顯示在這裡。',
      'Nothing yet': '暫無內容',
      'No match': '沒有相符項目',
      Delete: '刪除',
      'Delete key': '刪除金鑰',
      'Delete this key': '刪除此金鑰',
      'Reset counters': '重設計數',
      'Add tokens': '增加 Token',
      Amount: '數量',
      'Code from the email': '郵件中的驗證碼',
      Email: '電子郵件',
      'Email code login': '電子郵件驗證碼登入',
      Copied: '已複製',
      Checking: '檢查中',
      Creating: '建立中',
      'Counters are back to zero': '計數已歸零',
      'Key deleted': '金鑰已刪除',
      'Key ready': '金鑰已就緒',
      'Log cleared': '日誌已清空',
      'Quota updated': '配額已更新',
      Pasted: '已貼上',
      Remove: '移除',
      'Close menu': '關閉選單',
      'Open menu': '開啟選單',
      Escape: 'Esc',
      'Enter a key first.': '請先輸入金鑰。',
      'Paste the code first': '請先貼上驗證碼',
      'Network unreachable. Check the bridge is running.': '網路不可達。請確認 bridge 正在執行。',
    },
    'pt-BR': {
      'Sessions in the pool': 'Sessões no pool',
      'Google login': 'Login com Google',
      'Email code': 'Código por email',
      'Loaded sessions': 'Sessões carregadas',
      loading: 'carregando',
      'Open a link': 'Abrir um link',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        'Abra o link, conclua a tela de consentimento do Google e cole o link de callback em que o navegador parar. O bridge troca esse código por tokens.',
      'Open link': 'Abrir link',
      'No session yet. Add one with the email code or a pasted cookie.':
        'Nenhuma sessão ainda. Adicione uma com o código por email ou um cookie colado.',
      'Remove account': 'Remover conta',
      'Remove this session': 'Remover esta sessão',
      'The bridge rewrites data.txt and drops this session.': 'O bridge reescreve o data.txt e descarta esta sessão.',
      'Reading the last calls': 'Lendo as últimas chamadas',
      Clear: 'Limpar',
      'Live trail': 'Trilha ao vivo',
      'Filter by key, route, model, ip': 'Filtrar por chave, rota, modelo, ip',
      'Filter log': 'Filtrar registro',
      to: 'até',
      Apply: 'Aplicar',
      key: 'chave',
      model: 'modelo',
      'Admin access': 'Acesso administrativo',
      'Enter the admin key to manage this bridge.': 'Informe a chave de admin para gerenciar este bridge.',
      'paste your key': 'cole sua chave',
      Unlock: 'Desbloquear',
      'Kept in this tab only': 'Mantida apenas nesta aba',
      'Calls to the bridge will appear here.': 'As chamadas ao bridge aparecerão aqui.',
      'Nothing yet': 'Nada ainda',
      'No match': 'Nada encontrado',
      Delete: 'Excluir',
      'Delete key': 'Excluir chave',
      'Delete this key': 'Excluir esta chave',
      'Reset counters': 'Zerar contadores',
      'Add tokens': 'Adicionar tokens',
      Amount: 'Quantidade',
      'Code from the email': 'Código do email',
      Email: 'Email',
      'Email code login': 'Login por código de email',
      Copied: 'Copiado',
      Checking: 'Verificando',
      Creating: 'Criando',
      'Counters are back to zero': 'Contadores zerados',
      'Key deleted': 'Chave excluída',
      'Key ready': 'Chave pronta',
      'Log cleared': 'Registro limpo',
      'Quota updated': 'Cota atualizada',
      Pasted: 'Colado',
      Remove: 'Remover',
      'Close menu': 'Fechar menu',
      'Open menu': 'Abrir menu',
      Escape: 'Esc',
      'Enter a key first.': 'Informe uma chave primeiro.',
      'Paste the code first': 'Cole o código primeiro',
      'Network unreachable. Check the bridge is running.': 'Rede inacessível. Verifique se o bridge está rodando.',
    },
    ja: {
      'Sessions in the pool': 'プール内のセッション',
      'Google login': 'Google ログイン',
      'Email code': 'メールコード',
      'Loaded sessions': '読み込み済みセッション',
      loading: '読み込み中',
      'Open a link': 'リンクを開く',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        'リンクを開いて Google の同意画面を完了し、ブラウザが最後に開いたコールバックリンクを貼り付けてください。bridge がそのコードをトークンに交換します。',
      'Open link': 'リンクを開く',
      'No session yet. Add one with the email code or a pasted cookie.':
        'セッションがありません。メールコードか cookie の貼り付けで追加してください。',
      'Remove account': 'アカウントを削除',
      'Remove this session': 'このセッションを削除',
      'The bridge rewrites data.txt and drops this session.':
        'bridge は data.txt を書き換えてこのセッションを削除します。',
      'Reading the last calls': '直近の呼び出しを読み込み中',
      Clear: '消去',
      'Live trail': 'ライブトレイル',
      'Filter by key, route, model, ip': 'キー、ルート、モデル、IP で絞り込み',
      'Filter log': 'ログを絞り込み',
      to: '〜',
      Apply: '適用',
      key: 'キー',
      model: 'モデル',
      'Admin access': '管理者アクセス',
      'Enter the admin key to manage this bridge.':
        'この bridge を管理するには管理者キーを入力してください。',
      'paste your key': 'キーを貼り付け',
      Unlock: 'ロック解除',
      'Kept in this tab only': 'このタブにのみ保持',
      'Calls to the bridge will appear here.': 'bridge への呼び出しがここに表示されます。',
      'Nothing yet': 'まだありません',
      'No match': '一致なし',
      Delete: '削除',
      'Delete key': 'キーを削除',
      'Delete this key': 'このキーを削除',
      'Reset counters': 'カウンターをリセット',
      'Add tokens': 'トークンを追加',
      Amount: '数量',
      'Code from the email': 'メールのコード',
      Email: 'メール',
      'Email code login': 'メールコードでログイン',
      Copied: 'コピーしました',
      Checking: '確認中',
      Creating: '作成中',
      'Counters are back to zero': 'カウンターをゼロに戻しました',
      'Key deleted': 'キーを削除しました',
      'Key ready': 'キーの準備完了',
      'Log cleared': 'ログを消去しました',
      'Quota updated': '上限を更新しました',
      Pasted: '貼り付けました',
      Remove: '削除',
      'Close menu': 'メニューを閉じる',
      'Open menu': 'メニューを開く',
      Escape: 'Esc',
      'Enter a key first.': '先にキーを入力してください。',
      'Paste the code first': '先にコードを貼り付けてください',
      'Network unreachable. Check the bridge is running.':
        'ネットワークに接続できません。bridge が動作しているか確認してください。',
    },
    ko: {
      'Sessions in the pool': '풀의 세션',
      'Google login': 'Google 로그인',
      'Email code': '이메일 코드',
      'Loaded sessions': '불러온 세션',
      loading: '불러오는 중',
      'Open a link': '링크 열기',
      'Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.':
        '링크를 열어 Google 동의 화면을 마친 뒤 브라우저가 도착한 콜백 링크를 붙여넣으세요. bridge가 그 코드를 토큰으로 교환합니다.',
      'Open link': '링크 열기',
      'No session yet. Add one with the email code or a pasted cookie.':
        '세션이 없습니다. 이메일 코드나 붙여넣은 쿠키로 추가하세요.',
      'Remove account': '계정 제거',
      'Remove this session': '이 세션 제거',
      'The bridge rewrites data.txt and drops this session.':
        'bridge가 data.txt를 다시 쓰고 이 세션을 제거합니다.',
      'Reading the last calls': '최근 호출을 읽는 중',
      Clear: '지우기',
      'Live trail': '실시간 추적',
      'Filter by key, route, model, ip': '키, 경로, 모델, IP로 필터',
      'Filter log': '로그 필터',
      to: '부터',
      Apply: '적용',
      key: '키',
      model: '모델',
      'Admin access': '관리자 액세스',
      'Enter the admin key to manage this bridge.': '이 bridge를 관리하려면 관리자 키를 입력하세요.',
      'paste your key': '키를 붙여넣으세요',
      Unlock: '잠금 해제',
      'Kept in this tab only': '이 탭에만 보관',
      'Calls to the bridge will appear here.': 'bridge 호출이 여기에 표시됩니다.',
      'Nothing yet': '아직 없음',
      'No match': '일치 없음',
      Delete: '삭제',
      'Delete key': '키 삭제',
      'Delete this key': '이 키 삭제',
      'Reset counters': '카운터 초기화',
      'Add tokens': '토큰 추가',
      Amount: '수량',
      'Code from the email': '이메일 코드',
      Email: '이메일',
      'Email code login': '이메일 코드 로그인',
      Copied: '복사됨',
      Checking: '확인 중',
      Creating: '만드는 중',
      'Counters are back to zero': '카운터가 0으로 돌아갔습니다',
      'Key deleted': '키가 삭제되었습니다',
      'Key ready': '키 준비 완료',
      'Log cleared': '로그를 지웠습니다',
      'Quota updated': '할당량이 업데이트되었습니다',
      Pasted: '붙여넣음',
      Remove: '제거',
      'Close menu': '메뉴 닫기',
      'Open menu': '메뉴 열기',
      Escape: 'Esc',
      'Enter a key first.': '먼저 키를 입력하세요.',
      'Paste the code first': '먼저 코드를 붙여넣으세요',
      'Network unreachable. Check the bridge is running.':
        '네트워크에 연결할 수 없습니다. bridge가 실행 중인지 확인하세요.',
    },
  };

  Object.keys(EXTRA2).forEach((code) => {
    DICT[code] = Object.assign(DICT[code] || {}, EXTRA2[code]);
  });

  const EXTRA3 = {
    id: {
      About: 'Tentang',
      'Official website': 'Situs resmi',
      'API key': 'Kunci API',
      'Uses the admin proxy': 'Lewat proxy admin',
      'Live run with this key': 'Dijalankan langsung dengan kunci ini',
      'Bridge admin console': 'Konsol admin bridge',
    },
    'zh-CN': {
      About: '关于',
      'Official website': '官方网站',
      'API key': 'API 密钥',
      'Uses the admin proxy': '经由管理员代理',
      'Live run with this key': '用此密钥直接运行',
      'Bridge admin console': 'Bridge 管理控制台',
    },
    'zh-TW': {
      About: '關於',
      'Official website': '官方網站',
      'API key': 'API 金鑰',
      'Uses the admin proxy': '經由管理員代理',
      'Live run with this key': '用此金鑰直接執行',
      'Bridge admin console': 'Bridge 管理主控台',
    },
    'pt-BR': {
      About: 'Sobre',
      'Official website': 'Site oficial',
      'API key': 'Chave de API',
      'Uses the admin proxy': 'Via proxy admin',
      'Live run with this key': 'Execução direta com esta chave',
      'Bridge admin console': 'Console de admin do bridge',
    },
    ja: {
      About: 'このアプリについて',
      'Official website': '公式サイト',
      'API key': 'APIキー',
      'Uses the admin proxy': '管理者プロキシ経由',
      'Live run with this key': 'このキーで直接実行',
      'Bridge admin console': 'bridge 管理コンソール',
    },
    ko: {
      About: '정보',
      'Official website': '공식 사이트',
      'API key': 'API 키',
      'Uses the admin proxy': '관리자 프록시 사용',
      'Live run with this key': '이 키로 직접 실행',
      'Bridge admin console': 'bridge 관리 콘솔',
    },
  };

  Object.keys(EXTRA3).forEach((code) => {
    DICT[code] = Object.assign(DICT[code] || {}, EXTRA3[code]);
  });

  const EXTRA_RULES2 = {
    id: [
      [/^(\d+) of (\d+) calls$/, '$1 dari $2 panggilan'],
      [/ - with proxy/, ' - via proxy'],
      [/ - direct/, ' - langsung'],
    ],
    'zh-CN': [
      [/^(\d+) of (\d+) calls$/, '共 $2 次，显示 $1 次'],
      [/ - with proxy/, ' - 使用代理'],
      [/ - direct/, ' - 直连'],
    ],
    'zh-TW': [
      [/^(\d+) of (\d+) calls$/, '共 $2 次，顯示 $1 次'],
      [/ - with proxy/, ' - 使用代理'],
      [/ - direct/, ' - 直連'],
    ],
    'pt-BR': [
      [/^(\d+) of (\d+) calls$/, '$1 de $2 chamadas'],
      [/ - with proxy/, ' - com proxy'],
      [/ - direct/, ' - direto'],
    ],
    ja: [
      [/^(\d+) of (\d+) calls$/, '$2 件中 $1 件を表示'],
      [/ - with proxy/, ' - プロキシ経由'],
      [/ - direct/, ' - 直接'],
    ],
    ko: [
      [/^(\d+) of (\d+) calls$/, '$2개 중 $1개 표시'],
      [/ - with proxy/, ' - 프록시 사용'],
      [/ - direct/, ' - 직접'],
    ],
  };

  Object.keys(EXTRA_RULES2).forEach((code) => {
    PATTERNS[code] = (PATTERNS[code] || []).concat(EXTRA_RULES2[code]);
  });

  const ATTRS = ['placeholder', 'title', 'aria-label'];
  let lang = 'en';
  let observer = null;

  function translate(text) {
    if (lang === 'en') return text;
    const dict = DICT[lang];
    if (dict && Object.prototype.hasOwnProperty.call(dict, text)) return dict[text];
    const rules = PATTERNS[lang] || [];
    for (let i = 0; i < rules.length; i++) {
      if (rules[i][0].test(text)) return text.replace(rules[i][0], rules[i][1]);
    }
    return text;
  }

  function applyNode(node) {
    const src = node.__i18nSrc != null ? node.__i18nSrc : node.nodeValue;
    const out = translate(src);
    node.__i18nSrc = src;
    if (out !== node.nodeValue) node.nodeValue = out;
  }

  function walk(root) {
    if (!root) return;
    if (root.nodeType === 3) {
      if (root.nodeValue && root.nodeValue.trim()) applyNode(root);
      return;
    }
    if (root.nodeType !== 1) return;
    if (root.tagName === 'SCRIPT' || root.tagName === 'STYLE') return;
    for (let i = 0; i < root.childNodes.length; i++) walk(root.childNodes[i]);
    ATTRS.forEach((name) => {
      const value = root.getAttribute && root.getAttribute(name);
      if (!value) return;
      const key = 'data-i18n-' + name;
      const src = root.getAttribute(key) || value;
      const out = translate(src);
      root.setAttribute(key, src);
      if (out !== value) root.setAttribute(name, out);
    });
  }

  function apply() {
    if (!document.body) return;
    if (observer) observer.disconnect();
    walk(document.body);
    if (observer) {
      observer.observe(document.body, {
        childList: true,
        subtree: true,
        characterData: true,
        attributes: true,
        attributeFilter: ATTRS,
      });
    }
  }

  function start() {
    if (observer) return;
    observer = new MutationObserver(() => {
      observer.disconnect();
      walk(document.body);
      observer.observe(document.body, {
        childList: true,
        subtree: true,
        characterData: true,
        attributes: true,
        attributeFilter: ATTRS,
      });
    });
    apply();
  }

  function set(next) {
    lang = next === 'en' || DICT[next] ? next : 'en';
    document.documentElement.setAttribute('lang', lang);
    apply();
  }

  return {
    LANGS,
    t: translate,
    set,
    start,
    apply,
    get current() { return lang; },
  };
})();

window.I18N = I18N;
window.T = I18N.t;
