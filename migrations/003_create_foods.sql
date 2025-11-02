-- 创建食物表
CREATE TABLE foods (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    cuisine VARCHAR(50),
    category VARCHAR(50),
    spice_level INTEGER DEFAULT 3 CHECK (spice_level >= 1 AND spice_level <= 5),
    price_level INTEGER DEFAULT 3 CHECK (price_level >= 1 AND price_level <= 5),
    calories INTEGER CHECK (calories >= 0),
    preparation_time INTEGER CHECK (preparation_time >= 0), -- 分钟
    dietary_tags TEXT[] DEFAULT '{}',
    ingredients TEXT[] DEFAULT '{}',
    image_url VARCHAR(255),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 创建索引
CREATE INDEX idx_foods_name ON foods(name);
CREATE INDEX idx_foods_cuisine ON foods(cuisine);
CREATE INDEX idx_foods_category ON foods(category);
CREATE INDEX idx_foods_spice_level ON foods(spice_level);
CREATE INDEX idx_foods_price_level ON foods(price_level);
CREATE INDEX idx_foods_calories ON foods(calories);
CREATE INDEX idx_foods_dietary_tags ON foods USING GIN(dietary_tags);
CREATE INDEX idx_foods_ingredients ON foods USING GIN(ingredients);
CREATE INDEX idx_foods_created_at ON foods(created_at);

-- 创建更新时间触发器
CREATE TRIGGER update_foods_updated_at
    BEFORE UPDATE ON foods
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- 插入一些示例数据
INSERT INTO foods (name, description, cuisine, category, spice_level, price_level, calories, preparation_time, dietary_tags, ingredients) VALUES
('宫保鸡丁', '经典川菜，鸡肉配花生，口感麻辣鲜香', '川菜', '主菜', 4, 3, 280, 25, ARRAY['无麸质'], ARRAY['鸡肉', '花生', '干辣椒', '花椒', '葱姜蒜']),
('麻婆豆腐', '四川传统名菜，豆腐嫩滑，麻辣鲜香', '川菜', '主菜', 5, 2, 150, 20, ARRAY['素食', '高蛋白'], ARRAY['豆腐', '肉末', '豆瓣酱', '花椒', '葱花']),
('清蒸鲈鱼', '粤菜经典，保持鱼肉鲜美', '粤菜', '主菜', 1, 4, 200, 30, ARRAY['低脂', '高蛋白'], ARRAY['鲈鱼', '姜丝', '葱丝', '蒸鱼豉油']),
('意大利面', '经典番茄肉酱意面', '意大利菜', '主菜', 2, 3, 350, 25, ARRAY[]::TEXT[], ARRAY['意大利面', '牛肉', '番茄', '洋葱', '大蒜']),
('寿司拼盘', '新鲜三文鱼和金枪鱼寿司', '日本菜', '主菜', 1, 5, 220, 45, ARRAY['低卡', '高蛋白'], ARRAY['寿司米', '三文鱼', '金枪鱼', '海苔', '芥末']),
('北京烤鸭', '传统北京名菜，皮脆肉嫩', '京菜', '主菜', 2, 5, 450, 60, ARRAY[]::TEXT[], ARRAY['鸭子', '甜面酱', '葱丝', '黄瓜丝', '薄饼']),
('泰式冬阴功汤', '酸辣鲜香的泰式经典汤品', '泰菜', '汤', 4, 3, 120, 30, ARRAY['无麸质'], ARRAY['虾', '蘑菇', '番茄', '柠檬草', '辣椒', '香菜']),
('希腊沙拉', '新鲜蔬菜配羊奶酪', '地中海菜', '沙拉', 1, 2, 180, 15, ARRAY['素食', '低脂'], ARRAY['番茄', '黄瓜', '洋葱', '橄榄', '羊奶酪', '橄榄油']),
('墨西哥玉米饼', '牛肉配蔬菜的墨西哥风味', '墨西哥菜', '主菜', 3, 2, 320, 25, ARRAY[]::TEXT[], ARRAY['玉米饼', '牛肉', '生菜', '番茄', '芝士', '莎莎酱']),
('印度咖喱鸡', '香料丰富的印度经典咖喱', '印度菜', '主菜', 3, 3, 380, 35, ARRAY[]::TEXT[], ARRAY['鸡肉', '咖喱粉', '椰奶', '洋葱', '生姜', '大蒜']);