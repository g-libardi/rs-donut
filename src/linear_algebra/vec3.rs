use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

// --- The Macro Solution ---

// This macro generates all 4 combinations (T+T, T+&T, &T+T, &T+&T)
// for operations that return a Vec3 (e.g., Add, Sub).
macro_rules! impl_vec_vec_op {
    ($Trait:ident, $fn:ident) => {
        // Vec + Vec
        impl $Trait<Vec3> for Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: Vec3) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs.x),
                    y: self.y.$fn(rhs.y),
                    z: self.z.$fn(rhs.z),
                }
            }
        }
        // Vec + &Vec
        impl $Trait<&Vec3> for Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: &Vec3) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs.x),
                    y: self.y.$fn(rhs.y),
                    z: self.z.$fn(rhs.z),
                }
            }
        }
        // &Vec + Vec
        impl $Trait<Vec3> for &Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: Vec3) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs.x),
                    y: self.y.$fn(rhs.y),
                    z: self.z.$fn(rhs.z),
                }
            }
        }
        // &Vec + &Vec
        impl $Trait<&Vec3> for &Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: &Vec3) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs.x),
                    y: self.y.$fn(rhs.y),
                    z: self.z.$fn(rhs.z),
                }
            }
        }
    };
}

// This macro generates T*f64 and &T*f64
// for scalar operations (e.g., Mul, Div).
macro_rules! impl_vec_scalar_op {
    ($Trait:ident, $fn:ident) => {
        // Vec * f64
        impl $Trait<f64> for Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: f64) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs),
                    y: self.y.$fn(rhs),
                    z: self.z.$fn(rhs),
                }
            }
        }
        // &Vec * f64
        impl $Trait<f64> for &Vec3 {
            type Output = Vec3;
            fn $fn(self, rhs: f64) -> Self::Output {
                Vec3 {
                    x: self.x.$fn(rhs),
                    y: self.y.$fn(rhs),
                    z: self.z.$fn(rhs),
                }
            }
        }
    };
}

// --- Apply the Macros ---
// This replaces all your verbose code.
impl_vec_vec_op!(Add, add);
impl_vec_vec_op!(Sub, sub);
impl_vec_scalar_op!(Mul, mul);
impl_vec_scalar_op!(Div, div);

// --- Dot Product (Special Case) ---
// We write this manually (or with its own macro)
// because it returns f64, not Vec3.

impl Mul<Vec3> for Vec3 {
    type Output = f64;
    fn mul(self, rhs: Vec3) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}
impl Mul<&Vec3> for Vec3 {
    type Output = f64;
    fn mul(self, rhs: &Vec3) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}
impl Mul<Vec3> for &Vec3 {
    type Output = f64;
    fn mul(self, rhs: Vec3) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}
impl Mul<&Vec3> for &Vec3 {
    type Output = f64;
    fn mul(self, rhs: &Vec3) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}

// --- f64 * Vec ---
impl Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Self::Output {
        rhs * self // Reuses `impl Mul<f64> for Vec3`
    }
}
impl Mul<&Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, rhs: &Vec3) -> Self::Output {
        rhs * self // Reuses `impl Mul<f64> for &Vec3`
    }
}

// --- Matrix Multiplication ---
// Matrix is represented as column-major: [col0, col1, col2]
// Multiplying a 3x3 matrix by a Vec3 (column vector) gives a Vec3

impl Mul<[Vec3; 3]> for Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: [Vec3; 3]) -> Self::Output {
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Mul<&[Vec3; 3]> for Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: &[Vec3; 3]) -> Self::Output {
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Mul<[Vec3; 3]> for &Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: [Vec3; 3]) -> Self::Output {
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Mul<&[Vec3; 3]> for &Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: &[Vec3; 3]) -> Self::Output {
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Mul<&[Vec3]> for Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: &[Vec3]) -> Self::Output {
        assert!(matrix.len() >= 3, "Matrix must have at least 3 columns");
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Mul<&[Vec3]> for &Vec3 {
    type Output = Vec3;
    
    fn mul(self, matrix: &[Vec3]) -> Self::Output {
        assert!(matrix.len() >= 3, "Matrix must have at least 3 columns");
        Vec3 {
            x: Vec3 { x: matrix[0].x, y: matrix[1].x, z: matrix[2].x } * self,
            y: Vec3 { x: matrix[0].y, y: matrix[1].y, z: matrix[2].y } * self,
            z: Vec3 { x: matrix[0].z, y: matrix[1].z, z: matrix[2].z } * self,
        }
    }
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

    pub fn magnitude(&self) -> f64 {
        // Now that `impl Mul<&Vec3> for &Vec3` exists,
        // `self * self` works perfectly!
        (self * self).sqrt()
    }

    pub fn normalize(&self) -> Vec3 {
        self / self.magnitude()
    }
}
