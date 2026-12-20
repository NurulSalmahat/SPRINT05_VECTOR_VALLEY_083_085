pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

fn is_finite_vec3(v: Vec3) -> bool{
    v.iter().all(|x| x.is_finite())
}

fn is_finite_vec2(v: [f64; 2]) -> bool {
    v[0].is_finite() && v[1].is_finite()
}

fn is_finite_mat2(a: Mat2) -> bool {
    a[0][0].is_finite() && a[0][1].is_finite() && a[1][0].is_finite() && a[1][1].is_finite()
}

fn dot3(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(a: Vec3) -> f64 {
    dot3(a, a).sqrt()
}

fn norm2(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}

fn mat_mul_2x2(x: Mat2, y: Mat2) -> Mat2 {
    [
        [
            x[0][0] * y[0][0] + x[0][1] * y[1][0],
            x[0][0] * y[0][1] + x[0][1] * y[1][1],
        ],
        [
            x[1][0] * y[0][0] + x[1][1] * y[1][0],
            x[1][0] * y[0][1] + x[1][1] * y[1][1],
        ],
    ]
}

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if !scalars.iter().all(|k| k.is_finite()){
        return false;
    }

    let zero: Vec3 = [0.0, 0.0, 0.0];
    if !in_set(zero){
        return false;
    }

    let members: Vec<Vec3> = samples.iter().copied().filter(|&v| is_finite_vec3(v) && in_set(v)).collect();

    for &u in &members{
        for &v in &members{
            let sum = [u[0] + v[0], u[1] + v[1], u[2] + v[2]];
            if !is_finite_vec3(sum) || !in_set(sum) {
                return false;
            } 
        }
    }

    for &k in scalars {
        for &u in &members {
            let scaled = [k * u[0], k * u[1], k * u[2]];
            if !is_finite_vec3(scaled) || !in_set(scaled) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    if !is_finite_vec3(v1) || !is_finite_vec3(v2) || !is_finite_vec3(v3) {
        return None;
    }

    let inputs = [v1, v2, v3];
    let mut basis: [Vec3; 3] = [[0.0; 3]; 3];

    for i in 0..3 {
        let mut u = inputs[i];
        for j in 0..i {
            let proj = dot3(u, basis[j]);
            u = [
                u[0] - proj * basis[j][0],
                u[1] - proj * basis[j][1],
                u[2] - proj * basis[j][2],
            ];
        }

        let n = norm3(u);
        if !n.is_finite() || n <= EPS {
            return None;
        }

        basis[i] = [u[0] / n, u[1] / n, u[2] / n];
    }

    Some(basis)
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    let am = mat_mul_2x2(a, m);
    mat_mul_2x2(am, b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !is_finite_mat2(a) {
        return None;
    }

    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = trace * trace - 4.0 * det;

    if !disc.is_finite() || disc < -EPS {
        return None;
    }

    let sqrt_disc = disc.max(0.0).sqrt();
    let l1 = 0.5 * (trace - sqrt_disc);
    let l2 = 0.5 * (trace + sqrt_disc);

    if l1 <= l2 {
        Some((l1, l2))
    } else {
        Some((l2, l1))
    }
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !is_finite_mat2(a) || !lambda.is_finite() {
        return None;
    }

    let b00 = a[0][0] - lambda;
    let b01 = a[0][1];
    let b10 = a[1][0];
    let b11 = a[1][1] - lambda;

    let det = b00 * b11 - b01 * b10;
    let scale = 1.0 + b00.abs() + b01.abs() + b10.abs() + b11.abs();
    if !det.is_finite() || det.abs() > EPS * scale * 10.0 {
        return None;
    }

    let r0_norm = (b00 * b00 + b01 * b01).sqrt();
    let r1_norm = (b10 * b10 + b11 * b11).sqrt();

    if r0_norm <= EPS && r1_norm <= EPS {
        return Some([1.0, 0.0]);
    }

    let candidate = if r0_norm >= r1_norm {
        [-b01, b00]
    } else {
        [-b11, b10]
    };

    let n = norm2(candidate);
    if !n.is_finite() || n <= EPS {
        return None;
    }

    Some([candidate[0] / n, candidate[1] / n])
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !is_finite_mat2(a)
        || !lambda.is_finite()
        || !is_finite_vec2(v)
        || !tol.is_finite()
        || tol < 0.0
    {
        return false;
    }

    let v_norm = norm2(v);
    if v_norm <= EPS {
        return false;
    }

    if v_norm.is_finite() {
        let av = [
            a[0][0] * v[0] + a[0][1] * v[1],
            a[1][0] * v[0] + a[1][1] * v[1],
        ];
        let lv = [lambda * v[0], lambda * v[1]];
        if is_finite_vec2(av) && is_finite_vec2(lv) {
            let diff = [av[0] - lv[0], av[1] - lv[1]];
            let diff_norm = norm2(diff);
            if diff_norm.is_finite() {
                return diff_norm <= tol * v_norm;
            }
        }
    }

    // Fallback saat v_norm, A*v, atau lambda*v overflow di skala f64 ekstrem
    let m = v[0].abs().max(v[1].abs());
    if !m.is_finite() || m == 0.0 {
        return false;
    }
    let u = [v[0] / m, v[1] / m];
    let u_norm = norm2(u);
    if !u_norm.is_finite() || u_norm <= EPS {
        return false;
    }

    let au = [
        a[0][0] * u[0] + a[0][1] * u[1],
        a[1][0] * u[0] + a[1][1] * u[1],
    ];
    let lu = [lambda * u[0], lambda * u[1]];
    if !is_finite_vec2(au) || !is_finite_vec2(lu) {
        return false;
    }

    let diff_u = [au[0] - lu[0], au[1] - lu[1]];
    let diff_u_norm = norm2(diff_u);
    diff_u_norm.is_finite() && diff_u_norm <= tol * u_norm
}
#[cfg(test)]
mod tests;
