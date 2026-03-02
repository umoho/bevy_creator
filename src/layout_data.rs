use serde::{Deserialize, Serialize};

/// 布局方向
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayoutDirectionSpec {
    Row,
    #[default]
    Column,
}

/// 尺寸值
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayoutValueSpec {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
    Flex(f32),
}

/// 节点尺寸
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutSizeSpec {
    #[serde(default)]
    pub width: LayoutValueSpec,
    #[serde(default)]
    pub height: LayoutValueSpec,
    #[serde(default = "default_flex_shrink")]
    pub flex_shrink: f32,
}

impl Default for LayoutSizeSpec {
    fn default() -> Self {
        Self {
            width: LayoutValueSpec::Auto,
            height: LayoutValueSpec::Auto,
            flex_shrink: default_flex_shrink(),
        }
    }
}

/// 面板内容模式
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PanelContentSpec {
    #[default]
    None,
    Viewport,
    Scrollable {
        #[serde(default = "default_true")]
        show_scrollbar: bool,
        #[serde(default)]
        infinite_x: bool,
        #[serde(default)]
        infinite_y: bool,
    },
}

/// 递归布局节点
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutNodeSpec {
    Container {
        #[serde(default)]
        direction: LayoutDirectionSpec,
        #[serde(default)]
        size: LayoutSizeSpec,
        #[serde(default)]
        gap_px: f32,
        #[serde(default)]
        padding_px: f32,
        #[serde(default)]
        fill_gap_bg: bool,
        #[serde(default)]
        children: Vec<LayoutNodeSpec>,
    },
    Panel {
        title: String,
        #[serde(default)]
        panel_type: Option<String>,
        #[serde(default)]
        size: LayoutSizeSpec,
        #[serde(default)]
        content: PanelContentSpec,
    },
    Bar {
        text: String,
        #[serde(default)]
        size: LayoutSizeSpec,
        #[serde(default)]
        padding_x_px: f32,
        #[serde(default)]
        margin_bottom_px: f32,
        #[serde(default)]
        font_size_offset: f32,
    },
}

/// 从 RON 解析布局规格
pub fn parse_layout_ron(source: &str) -> Result<LayoutNodeSpec, ron::error::SpannedError> {
    ron::from_str(source)
}

/// 将布局规格序列化为 RON
pub fn to_layout_ron_pretty(spec: &LayoutNodeSpec) -> Result<String, ron::Error> {
    let pretty = ron::ser::PrettyConfig::new()
        .depth_limit(6)
        .separate_tuple_members(true)
        .enumerate_arrays(true);
    ron::ser::to_string_pretty(spec, pretty)
}

fn default_true() -> bool {
    true
}

fn default_flex_shrink() -> f32 {
    1.0
}
