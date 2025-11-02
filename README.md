# 食物推荐App (Food Recommendation App)

基于Rust开发的智能食物推荐系统，采用Axum Web框架和PostgreSQL数据库，遵循清洁架构和DDD设计模式。

## 🎯 项目概述

这是一个现代化的食物推荐系统，具备完整的Web API、数据库管理和测试框架。项目采用模块化设计，确保代码的可维护性和可扩展性。

## ✅ 当前状态 (Phase 2 已完成)

### 🚀 核心功能
- [x] **完整项目架构** - 清洁架构 + DDD设计模式
- [x] **Web服务器** - Axum框架 + 异步处理
- [x] **数据库层** - PostgreSQL + SQLx类型安全操作
- [x] **Repository模式** - 抽象数据访问层
- [x] **食物管理API** - 完整的CRUD操作
- [x] **数据库迁移** - 5个表的完整架构
- [x] **测试框架** - API测试 + 验证脚本
- [x] **Docker支持** - 容器化部署
- [x] **文档完整** - 项目规范 + API文档

### 🛠️ 技术特性
- [x] **类型安全** - 编译时类型检查
- [x] **异步编程** - Tokio运行时
- [x] **错误处理** - 统一错误管理系统
- [x] **配置管理** - 环境变量配置
- [x] **连接池** - 数据库连接优化
- [x] **JSON序列化** - Serde自动处理
- [x] **UUID主键** - 分布式系统兼容
- [x] **健康检查** - 系统状态监控

### 🚧 下一阶段 (Phase 3)
- [ ] 用户注册登录系统
- [ ] JWT认证中间件
- [ ] 密码加密存储
- [ ] 用户权限管理

## 🚀 快速开始

### 环境要求
- **Rust** 1.75+
- **PostgreSQL** 14+ (本地安装或Docker)
- **Git** (版本控制)

### 本地开发 (推荐)

1. **克隆项目**
```bash
git clone <repository-url>
cd food-recommendation-app
```

2. **配置环境变量**
```bash
cp .env.example .env
# 编辑 .env 文件，配置数据库连接信息
```

3. **数据库设置**
```bash
# 方式1: 使用本地PostgreSQL
sudo -u postgres psql -c "CREATE DATABASE foodapp_db;"
sudo -u postgres psql -c "ALTER USER postgres PASSWORD 'password';"

# 方式2: 使用Docker (可选)
docker-compose up postgres -d
```

4. **运行数据库迁移**
```bash
# 项目会在首次启动时自动运行迁移
# 或手动运行:
psql -U postgres -d foodapp_db -f migrations/001_create_users.sql
# ... 依次运行所有迁移文件
```

5. **编译和运行**
```bash
# 编译项目
cargo build --release

# 启动服务器
./target/release/server
```

6. **验证服务**
```bash
# 健康检查
curl --noproxy "*" http://127.0.0.1:3000/health

# 测试API
curl --noproxy "*" http://127.0.0.1:3000/api/v1/foods
```

### Docker 部署

```bash
# 构建镜像
docker build -t food-recommendation-app .

# 启动服务
docker-compose up -d
```

## 📁 项目结构 (清洁架构)

```
src/
├── main.rs                 # 🚀 应用入口点
├── config/                 # ⚙️ 配置管理
│   ├── app_config.rs       # 应用配置
│   └── mod.rs
├── domain/                 # 🏛️ 领域层 (核心业务逻辑)
│   ├── entities/           # 实体模型
│   │   ├── user.rs         # 用户实体
│   │   ├── food.rs         # 食物实体
│   │   ├── rating.rs       # 评价实体
│   │   └── recommendation.rs # 推荐实体
│   ├── value_objects/      # 值对象
│   │   ├── food_category.rs    # 食物分类
│   │   ├── nutrition_info.rs    # 营养信息
│   │   └── user_preferences.rs  # 用户偏好
│   ├── repositories/       # 仓储接口
│   │   ├── user_repository.rs
│   │   ├── food_repository.rs
│   │   ├── rating_repository.rs
│   │   └── recommendation_repository.rs
│   └── mod.rs
├── application/            # 🔧 应用层 (业务用例)
│   ├── services/          # 应用服务
│   ├── use_cases/         # 业务用例
│   └── mod.rs
├── infrastructure/        # 🔌 基础设施层 (技术实现)
│   ├── database/          # 数据库实现
│   │   ├── connection.rs  # 连接管理
│   │   └── repositories_impl/  # 仓储实现
│   │       ├── postgres_user_repository.rs
│   │       ├── postgres_food_repository.rs
│   │       ├── postgres_rating_repository.rs
│   │       └── postgres_recommendation_repository.rs
│   └── mod.rs
├── interfaces/            # 🌐 接口层 (外部交互)
│   └── api/              # REST API
│       ├── handlers/     # 请求处理器
│       │   ├── food_handlers.rs
│       │   └── health_handlers.rs
│       ├── routes/       # 路由定义
│       │   ├── food_routes.rs
│       │   └── health_routes.rs
│       ├── server.rs     # 服务器配置
│       └── mod.rs
└── utils/                # 🛠️ 工具模块
    ├── error.rs          # 错误处理
    └── mod.rs
```

## 🌐 API文档 (已实现)

### 健康检查
- `GET /health` - 服务器健康状态和版本信息

### 食物管理 API
- `GET /api/v1/foods` - 获取所有食物列表 (支持分页)
- `GET /api/v1/foods/:id` - 根据ID获取单个食物
- `GET /api/v1/foods/popular` - 获取热门食物 (按评分排序)
- `POST /api/v1/foods` - 创建新食物

### API 响应格式
```json
{
  "foods": [...],
  "total": 10,
  "limit": 20,
  "offset": 0
}
```

## 📋 开发计划

### ✅ 已完成阶段
- **阶段1**: 🏗️ 基础项目架构 (清洁架构 + DDD)
- **阶段2**: 🗄️ 数据库和模型层 (PostgreSQL + Repository)

### 🚧 当前阶段 - Phase 3: 用户系统
- [ ] 用户注册API
- [ ] 用户登录API
- [ ] JWT认证中间件
- [ ] 密码加密存储
- [ ] 用户资料管理

### 📅 后续规划
- **阶段4**: 🍽️ 食物管理完善 (搜索、更新、删除)
- **阶段5**: ⭐ 评价系统 (评分、评论、统计)
- **阶段6**: 🤖 基础推荐算法 (协同过滤、内容推荐)
- **阶段7**: ⚡ 性能优化和缓存 (Redis缓存)
- **阶段8**: 🧪 测试完善和API文档
- **阶段9**: 🔬 高级推荐算法 (机器学习)
- **阶段10**: 🚀 部署和监控 (CI/CD + 监控)

## 🛠️ 技术栈

### 核心框架
- **Web框架**: Axum 0.7 - 高性能异步Web框架
- **数据库**: PostgreSQL 14+ - 关系型数据库
- **ORM**: SQLx 0.7 - 类型安全的异步SQL库
- **异步运行时**: Tokio - 异步IO运行时

### 数据处理
- **序列化**: Serde - JSON序列化/反序列化
- **UUID**: uuid crate - 分布式唯一ID
- **数值计算**: BigDecimal - 精确数值计算
- **时间处理**: Chrono - 日期时间处理

### 安全认证
- **认证**: JWT (jsonwebtoken) - 无状态认证
- **密码加密**: bcrypt - 安全密码哈希
- **验证**: validator - 数据验证

### 开发工具
- **日志**: tracing + tracing-subscriber - 结构化日志
- **配置**: config + dotenvy - 配置管理
- **错误处理**: anyhow + thiserror - 错误处理
- **测试**: 内置测试框架 + reqwest (HTTP测试)

### 容器化
- **Docker**: 容器化部署
- **Docker Compose**: 多容器编排

## 🧪 测试

### API 测试
项目包含完整的API测试框架：

```bash
# 运行完整API测试套件
./validate_step2.sh

# 或运行简化版测试
./validate_step2_simple.sh
```

### 手动测试步骤
详细的API测试步骤请参考：`docs/api_test_step_02.md`

### 测试覆盖
- ✅ 服务器健康检查
- ✅ 食物CRUD操作
- ✅ 数据库连接验证
- ✅ 错误处理测试
- ✅ 性能基准测试

## 📚 文档

- **[项目设计规范](docs/project_specs.md)** - 详细的项目设计和架构说明
- **[Phase 1 总结](docs/step_01.md)** - 第一阶段开发总结
- **[Phase 2 总结](docs/step_02.md)** - 第二阶段开发总结
- **[API 测试步骤](docs/api_test_step_02.md)** - 详细的API测试指南
- **[阶段总结](phase_summary.md)** - 整体开发进度总结

## 🤝 贡献指南

1. **Fork** 项目到你的GitHub
2. **创建特性分支** (`git checkout -b feature/amazing-feature`)
3. **提交更改** (`git commit -m 'Add some amazing feature'`)
4. **推送分支** (`git push origin feature/amazing-feature`)
5. **打开 Pull Request**

### 代码规范
- 遵循Rust官方代码风格
- 添加适当的注释和文档
- 确保所有测试通过
- 更新相关文档

## 📄 许可证

本项目采用 MIT 许可证 - 详见 [LICENSE](LICENSE) 文件

## 🙏 致谢

感谢所有为这个项目做出贡献的开发者和开源社区。

---

**🚀 现在就开始你的美食推荐之旅吧！**

如果你喜欢这个项目，请给它一个 ⭐️