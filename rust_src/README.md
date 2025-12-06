# SecScoreDB (Rust Implementation)

SecScoreDB 是一个安全评分数据库系统的 Rust 实现版本。本项目是从原始 C++23 项目完整重写而来，保持了相同的功能和代码设计。

## 项目结构

```
rust_src/
├── Cargo.toml              # 主项目配置
├── src/
│   ├── lib.rs              # 库入口
│   ├── ssdb_type.rs        # 核心类型定义 (t_metadata, EventType)
│   ├── schema.rs           # Schema 定义 (FieldType, SchemaDef)
│   ├── permission.rs       # 权限系统
│   ├── student.rs          # 学生实体
│   ├── group.rs            # 分组实体
│   ├── event.rs            # 事件实体
│   ├── user.rs             # 用户实体
│   ├── file_helper.rs      # 数据库文件操作
│   ├── user_manager.rs     # 用户管理器
│   ├── dynamic_fields.rs   # 动态字段访问包装器
│   └── secscoredb.rs       # 主数据库类
└── wrappers/
    └── websockets/
        ├── Cargo.toml      # WebSocket 服务器配置
        └── src/
            ├── main.rs     # WebSocket 服务器入口
            ├── errors.rs   # API 错误类型
            ├── json_utils.rs # JSON 工具函数
            ├── protocol.rs # 协议定义
            └── handlers.rs # API 处理器
```

## 依赖

- serde / serde_json - 序列化
- bincode - 二进制序列化
- chrono - 日期时间处理
- thiserror - 错误处理
- tokio - 异步运行时 (WebSocket 服务器)
- tokio-tungstenite - WebSocket 库

## 构建

```bash
cd rust_src
cargo build
```

## 运行测试

```bash
cd rust_src
cargo test
```

## 运行 WebSocket 服务器

```bash
cd rust_src
cargo run -p secscoredb-websockets -- --port 8765 --db ./data
```

### 命令行选项

- `--port <number>` - WebSocket 服务器端口 (默认: 8765)
- `--db <path>` - 数据库目录路径 (默认: ./data)

## 主要功能

### 核心库 (secscoredb)

- **Student** - 学生实体管理
- **Group** - 分组实体管理
- **Event** - 事件记录
- **User** - 用户管理
- **Permission** - 权限系统 (READ, WRITE, DELETE, ROOT)
- **Schema** - 动态字段 Schema
- **Persistence** - 数据持久化 (bincode 二进制格式)

### WebSocket API

支持以下类别的操作：

- **system** - 系统操作 (define, commit)
- **student** - 学生 CRUD 操作
- **group** - 分组 CRUD 操作
- **event** - 事件操作
- **user** - 用户管理

## 与 C++ 版本的对比

| 功能 | C++ | Rust |
|------|-----|------|
| 序列化 | Cereal | bincode + serde |
| WebSocket | IXWebSocket | tokio-tungstenite |
| JSON | nlohmann::json | serde_json |
| 错误处理 | 异常 | Result<T, E> |
| 智能指针 | std::shared_ptr | Arc/Rc |
| 并发 | std::mutex | tokio::sync::Mutex |

## 许可证

LGPL-2.1
