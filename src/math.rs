macro_rules! def_types {
    ($( $name:ident { $($field:ident),+ } ),+) => {
        $(
            #[repr(C)]
            #[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
            pub struct $name {
                $(pub $field: f32,)+
            }

            impl $name {
                pub const ZERO: Self = Self { $($field: 0.0,)+ };
                pub const ONE: Self = Self { $($field: 1.0,)+ };

                pub const fn new($($field: f32,)+) -> Self {
                    Self {
                        $($field,)+
                    }
                }
            }
        )+
    };
}

impl Rectangle {
    /// left bound (X)
    pub const fn left(&self) -> f32 {
        self.x
    }
    /// right bound (X)
    pub const fn right(&self) -> f32 {
        self.x + self.width
    }
    /// upper bound (Y)
    pub const fn top(&self) -> f32 {
        self.y
    }
    /// lower bound (Y)
    pub const fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// (width, height) of the rectangle
    pub const fn size(&self) -> Vector2 {
        Vector2::new(self.width, self.height)
    }
}

pub type Quaternion = Vector4;

def_types! {
    Vector2 {x, y},
    Vector3 {x, y, z},
    Vector4 {x, y, z, w},
    Matrix {
        m0, m4, m8, m12,
        m1, m5, m9, m13,
        m2, m6, m10, m14,
        m3, m7, m11, m15
    },
    Rectangle {x, y, width, height}
}
