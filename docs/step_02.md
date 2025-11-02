# 步骤2：数据库和模型层开发总结

## 📋 概述

本文档总结了食物推荐App项目第二阶段（数据库和模型层开发）的完整实施过程和成果。本阶段成功建立了完整的数据库架构、Repository模式，并实现了基础的数据访问层。

## 🎯 阶段目标

- ✅ 建立PostgreSQL数据库连接
- ✅ 创建完整的数据库迁移脚本
- ✅ 实现Repository设计模式
- ✅ 建立基础的CRUD操作
- ✅ 集成数据库连接到Web服务器
- ✅ 创建食物管理API端点

## 🏗️ 实施过程

### 1. 数据库架构设计

#### 1.1 数据库表结构
创建了5个核心表来支持食物推荐系统：

```sql
-- 用户表
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 用户偏好表
CREATE TABLE user_preferences (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    dietary_restrictions TEXT[] DEFAULT '{}',
    preferred_cuisines TEXT[] DEFAULT '{}',
    spice_level INTEGER DEFAULT 3 CHECK (spice_level >= 1 AND spice_level <= 5),
    calorie_target INTEGER CHECK (calorie_target > 0),
    budget_range INTEGER CHECK (budget_range >= 1 AND budget_range <= 5),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id)
);

-- 食物表
CREATE TABLE foods (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    cuisine VARCHAR(50),
    category VARCHAR(50),
    spice_level INTEGER DEFAULT 3 CHECK (spice_level >= 1 AND spice_level <= 5),
    price_level INTEGER DEFAULT 3 CHECK (price_level >= 1 AND price_level <= 5),
    calories INTEGER CHECK (calories >= 0),
    preparation_time INTEGER CHECK (preparation_time >= 0),
    dietary_tags TEXT[] DEFAULT '{}',
    ingredients TEXT[] DEFAULT '{}',
    image_url VARCHAR(255),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 评价表
CREATE TABLE ratings (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    food_id UUID NOT NULL REFERENCES foods(id) ON DELETE CASCADE,
    rating INTEGER NOT NULL CHECK (rating >= 1 AND rating <= 5),
    review TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id, food_id)
);

-- 推荐表
CREATE TABLE recommendations (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    food_id UUID NOT NULL REFERENCES foods(id) ON DELETE CASCADE,
    score DECIMAL(5,4) NOT NULL CHECK (score >= 0.0 AND score <= 1.0),
    algorithm_type VARCHAR(50) NOT NULL DEFAULT 'hybrid',
    context JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_viewed BOOLEAN DEFAULT FALSE,
    is_interacted BOOLEAN DEFAULT FALSE
);
```

#### 1.2 迁移脚本
创建了5个迁移文件：

```
migrations/
├── 001_create_users.sql           # 用户表和触发器
├── 002_create_user_preferences.sql # 用户偏好表
├── 003_create_foods.sql           # 食物表和示例数据
├── 004_create_ratings.sql          # 评价表
└── 005_create_recommendations.sql  # 推荐表
```

**特色功能**：
- 自动更新的时间戳触发器
- UUID主键生成
- 外键约束和级联删除
- 数组类型支持（PostgreSQL特性）
- JSONB类型支持（灵活的上下文信息）

### 2. 数据库连接层

#### 2.1 连接池配置
```rust
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn new(config: &AppConfig) -> Result<Self, AppError> {
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .min_connections(5)
            .acquire_timeout(Duration::from_secs(30))
            .idle_timeout(Duration::from_secs(600))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&config.database_url)
            .await?;

        // 运行迁移
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| AppError::Database(format!("Migration failed: {}", e)))?;

        Ok(Database { pool })
    }
}
```

**连接池特性**：
- 最大连接数：20
- 最小连接数：5
- 获取超时：30秒
- 空闲超时：10分钟
- 连接生命周期：30分钟

#### 2.2 健康检查
```rust
pub async fn health_check(&self) -> Result<(), AppError> {
    let result = sqlx::query("SELECT 1")
        .fetch_one(self.pool())
        .await;

    match result {
        Ok(_) => {
            tracing::info!("Database health check passed");
            Ok(())
        }
        Err(e) => {
            tracing::error!("Database health check failed: {}", e);
            Err(AppError::Database(e))
        }
    }
}
```

### 3. Repository模式实现

#### 3.1 Repository接口设计
采用接口-实现分离的Repository模式：

```rust
#[async_trait]
pub trait FoodRepository: Send + Sync {
    async fn create(&self, food: CreateFood) -> Result<Food>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Food>>;
    async fn find_all(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Food>>;
    async fn find_by_name(&self, name: &str) -> Result<Vec<Food>>;
    async fn find_by_cuisine(&self, cuisine: &str) -> Result<Vec<Food>>;
    async fn find_by_category(&self, category: &str) -> Result<Vec<Food>>;
    async fn search(&self, query: &str, limit: Option<i64>) -> Result<Vec<Food>>;
    async fn update(&self, id: Uuid, food: UpdateFood) -> Result<Option<Food>>;
    async fn delete(&self, id: Uuid) -> Result<bool>;
    async fn count(&self) -> Result<i64>;
    async fn get_popular(&self, limit: i64) -> Result<Vec<Food>>;
}
```

#### 3.2 PostgreSQL实现
为每个Repository创建了具体的PostgreSQL实现：

**食物Repository实现特点**：
- 类型安全的SQL查询（SQLx宏）
- 错误处理和类型转换
- 支持分页和搜索
- 灵活的更新操作（COALESCE策略）

```rust
#[async_trait]
impl FoodRepository for PostgresFoodRepository {
    async fn create(&self, food: CreateFood) -> RepositoryResult<Food> {
        let food_id = Uuid::new_v4();

        let food = sqlx::query_as!(
            Food,
            r#"
            INSERT INTO foods (
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            "#,
            food_id, food.name, food.description, food.cuisine, food.category,
            food.spice_level, food.price_level, food.calories, food.preparation_time,
            &food.dietary_tags, &food.ingredients, food.image_url
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryResult::Err(crate::domain::repositories::RepositoryError::Database(e.to_string())))?;

        Ok(food)
    }
}
```

#### 3.3 示例数据
在食物表迁移中插入了10个示例食物：
- 宫保鸡丁（川菜）
- 麻婆豆腐（川菜）
- 清蒸鲈鱼（粤菜）
- 意大利面（意大利菜）
- 寿司拼盘（日本菜）
- 北京烤鸭（京菜）
- 泰式冬阴功汤（泰菜）
- 希腊沙拉（地中海菜）
- 墨西哥玉米饼（墨西哥菜）
- 印度咖喱鸡（印度菜）

### 4. Web API集成

#### 4.1 食物管理API
创建了完整的食物管理API端点：

```rust
// GET /api/v1/foods - 获取食物列表
pub async fn get_foods(
    State(database): State<Database>,
    Query(query): Query<FoodQuery>,
) -> Result<Json<FoodResponse>, AppError>

// GET /api/v1/foods/:id - 获取特定食物
pub async fn get_food_by_id(
    State(database): State<Database>,
    Path(id): Path<Uuid>,
) -> Result<Json<Food>, AppError>

// POST /api/v1/foods - 创建新食物
pub async fn create_food(
    State(database): State<Database>,
    Json(request): Json<CreateFoodRequest>,
) -> Result<Json<Food>, AppError>

// GET /api/v1/foods/popular - 获取热门食物
pub async fn get_popular_foods(
    State(database): State<Database>,
) -> Result<Json<Vec<Food>>, AppError>
```

#### 4.2 请求/响应模型
```rust
#[derive(Deserialize)]
pub struct FoodQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub search: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
}

#[derive(Serialize)]
pub struct FoodResponse {
    pub foods: Vec<Food>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}
```

### 5. 服务器集成

#### 5.1 数据库连接集成
```rust
pub async fn create_server(config: AppConfig) -> Result<()> {
    // 初始化数据库连接
    let database = Database::new(&config).await?;

    // 执行数据库健康检查
    database.health_check().await?;

    // 创建应用
    let app = Router::new()
        .nest("/api/v1", Router::new()
            .merge(food_routes(database.clone()))
            .merge(health_routes()))
        .merge(health_routes())
        .layer(TraceLayer::new_for_http());

    // 启动服务器
    // ...
}
```

## 🧪 技术实现亮点

### 1. 类型安全的数据库访问
- **SQLx宏**: 编译时验证SQL查询
- **类型映射**: 自动映射PostgreSQL类型到Rust类型
- **错误处理**: 统一的错误处理机制

### 2. Repository模式的优势
- **接口分离**: 业务逻辑与数据访问解耦
- **可测试性**: 易于Mock和单元测试
- **可扩展性**: 支持多种数据库实现

### 3. 异步数据库操作
- **Tokio集成**: 完全异步的数据库操作
- **连接池**: 高效的连接管理
- **并发安全**: Repository实现了Send + Sync

### 4. 数据库迁移管理
- **版本控制**: SQL迁移文件版本化
- **自动执行**: 启动时自动运行迁移
- **回滚支持**: 支持迁移回滚（未实现但已预留）

## 📊 代码统计

### 文件数量
- **迁移文件**: 5个
- **Repository接口**: 4个
- **Repository实现**: 4个
- **API处理器**: 1个
- **路由模块**: 1个
- **数据库连接**: 1个

### 代码行数
- **迁移SQL**: ~200行
- **Repository接口**: ~100行
- **Repository实现**: ~800行
- **API处理器**: ~150行
- **数据库连接**: ~100行
- **总计**: ~1,350行

## 🔧 开发工具和最佳实践

### 1. SQLx最佳实践
```rust
// 使用查询宏进行类型安全查询
sqlx::query_as!(Food, "SELECT * FROM foods WHERE id = $1", id)
    .fetch_one(&pool)
    .await

// 错误处理模式
.map_err(|e| RepositoryError::Database(e.to_string()))
```

### 2. 异步编程模式
```rust
#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: CreateUser) -> RepositoryResult<User> {
        // 异步数据库操作
        let user = sqlx::query_as!(...).fetch_one(&self.pool).await?;
        Ok(user)
    }
}
```

### 3. 错误处理策略
```rust
pub enum RepositoryError {
    Database(String),
    NotFound,
    Conflict(String),
    Validation(String),
}
```

## 🚨 遇到的挑战和解决方案

### 1. SQLx编译时数据库连接
**问题**: SQLx宏在编译时需要连接数据库验证查询
**解决方案**:
- 配置了开发环境数据库连接
- 使用环境变量管理数据库URL
- 在Docker环境中提供数据库服务

### 2. 复杂查询的类型映射
**问题**: 动态更新查询的类型安全
**解决方案**:
- 使用COALESCE函数简化更新逻辑
- 保持查询静态化以提高类型安全性
- 为复杂操作编写专门的Repository方法

### 3. 异步trait对象
**问题**: Rust异步trait需要特殊处理
**解决方案**:
- 使用`async-trait`宏
- 确保所有Repository实现`Send + Sync`
- 正确处理异步生命周期

## 📈 性能优化

### 1. 数据库索引
```sql
-- 关键字段索引
CREATE INDEX idx_foods_name ON foods(name);
CREATE INDEX idx_foods_cuisine ON foods(cuisine);
CREATE INDEX idx_foods_category ON foods(category);
CREATE INDEX idx_foods_dietary_tags ON foods USING GIN(dietary_tags);

-- 复合索引
CREATE INDEX idx_ratings_user_food ON ratings(user_id, food_id);
CREATE INDEX idx_recommendations_user_score ON recommendations(user_id, score DESC);
```

### 2. 连接池配置
- **最小连接数**: 5（减少冷启动）
- **最大连接数**: 20（控制资源使用）
- **连接生命周期**: 30分钟（避免长时间连接问题）

### 3. 查询优化
- 使用LIMIT进行分页
- 利用索引进行过滤
- 避免N+1查询问题

## 🔄 与第一阶段的集成

### 1. 配置系统扩展
- 添加了数据库URL配置
- 支持环境变量配置
- 保持了配置的灵活性

### 2. 错误处理统一
- 扩展了AppError枚举
- 保持了一致的错误处理模式
- 支持数据库错误的优雅处理

### 3. 日志系统集成
- 数据库操作日志记录
- 健康检查状态日志
- 错误详细信息记录

## 📝 API文档

### 食物管理API

#### 获取食物列表
```
GET /api/v1/foods
Query Parameters:
- limit: 可选，默认20
- offset: 可选，默认0
- search: 可选，搜索关键词
- cuisine: 可选，菜系筛选
- category: 可选，分类筛选

Response:
{
  "foods": [...],
  "total": 10,
  "limit": 20,
  "offset": 0
}
```

#### 获取单个食物
```
GET /api/v1/foods/{id}
Response: Food对象
```

#### 创建食物
```
POST /api/v1/foods
Request Body: CreateFoodRequest
Response: 创建的Food对象
```

#### 获取热门食物
```
GET /api/v1/foods/popular
Response: Food对象数组（限制10个）
```

## 🎯 下一步计划

### 即将实现的功能
1. **用户认证系统**: JWT token生成和验证
2. **用户注册/登录API**: 完整的用户管理
3. **评价系统**: 食物评价和评分
4. **基础推荐算法**: 基于内容的推荐
5. **API文档**: OpenAPI/Swagger文档

### 技术债务
1. **单元测试**: Repository层的单元测试
2. **集成测试**: API端点的集成测试
3. **性能测试**: 数据库查询性能测试
4. **文档完善**: 详细的API文档

## 🎉 总结

第二阶段成功建立了完整的数据访问层，为后续的功能开发奠定了坚实的基础。

### 主要成就
- ✅ **完整的数据库架构**: 5个核心表，支持复杂的推荐算法
- ✅ **Repository模式**: 类型安全、可测试的数据访问层
- ✅ **异步数据库操作**: 高性能的并发数据库访问
- ✅ **基础CRUD API**: 完整的食物管理功能
- ✅ **数据库迁移管理**: 版本化的数据库结构管理

### 技术亮点
- **类型安全**: SQLx提供的编译时类型检查
- **异步性能**: 基于Tokio的高性能异步操作
- **可扩展架构**: Repository模式支持多种数据库
- **错误处理**: 统一的错误处理和日志记录
- **开发效率**: 类型安全的数据库操作减少运行时错误

### 项目状态
**总体进度**: 30% ✅
**当前状态**: 🟢 健康 - 数据库和模型层完成
**下一阶段**: 🚀 准备进入用户系统和认证开发

第二阶段为项目提供了坚实的数据基础，所有的核心数据结构和访问模式都已经建立完成。项目现在具备了处理复杂业务逻辑的能力！