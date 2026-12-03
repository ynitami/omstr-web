use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeographicCoordinate {
    pub latitude: f64,
    pub longitude: f64,
}

impl GeographicCoordinate {
    pub const fn new(latitude: f64, longitude: f64) -> Self {
        GeographicCoordinate { latitude, longitude }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GridCoordinate {
    pub easting: f64,
    pub northing: f64,
}

impl GridCoordinate {
    pub const fn new(easting: f64, northing: f64) -> Self {
        GridCoordinate { easting, northing }
    }

    pub fn distance(&self, other: &GridCoordinate) -> f64 {
        (other.easting - self.easting).hypot(other.northing - self.northing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ellipsoid {
    pub semi_major_axis: f64,
    pub inverse_flattening: f64,
}

impl Ellipsoid {
    pub const GRS80: Ellipsoid = Ellipsoid { semi_major_axis: 6_378_137.0, inverse_flattening: 298.257222101 };
    pub const WGS84: Ellipsoid = Ellipsoid { semi_major_axis: 6_378_137.0, inverse_flattening: 298.257223563 };

    pub fn flattening(&self) -> f64 {
        1.0 / self.inverse_flattening
    }

    pub fn eccentricity(&self) -> f64 {
        let f = self.flattening();
        (f * (2.0 - f)).sqrt()
    }

    pub fn third_flattening(&self) -> f64 {
        let f = self.flattening();
        f / (2.0 - f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransverseMercator {
    pub ellipsoid: Ellipsoid,
    pub latitude_of_origin: f64,
    pub central_meridian: f64,
    pub scale_factor: f64,
    pub false_easting: f64,
    pub false_northing: f64,
}

impl TransverseMercator {
    pub fn local(origin: GeographicCoordinate) -> TransverseMercator {
        TransverseMercator::local_on(origin, Ellipsoid::WGS84)
    }

    pub fn local_on(origin: GeographicCoordinate, ellipsoid: Ellipsoid) -> TransverseMercator {
        TransverseMercator {
            ellipsoid,
            latitude_of_origin: origin.latitude,
            central_meridian: origin.longitude,
            scale_factor: 1.0,
            false_easting: 0.0,
            false_northing: 0.0,
        }
    }

    pub fn grid(&self, point: GeographicCoordinate) -> GridCoordinate {
        let series = KruegerSeries::new(&self.ellipsoid);
        let lambda = radians(point.longitude - self.central_meridian);
        let tau_prime = series.conformal_tangent(radians(point.latitude).tan());
        let xi_prime = tau_prime.atan2(lambda.cos());
        let eta_prime = (lambda.sin() / (tau_prime * tau_prime + lambda.cos() * lambda.cos()).sqrt()).asinh();
        let mut xi = xi_prime;
        let mut eta = eta_prime;
        for (j, alpha) in series.alpha.iter().enumerate() {
            let k = 2.0 * (j + 1) as f64;
            xi += alpha * (k * xi_prime).sin() * (k * eta_prime).cosh();
            eta += alpha * (k * xi_prime).cos() * (k * eta_prime).sinh();
        }
        let k0_a = self.scale_factor * series.rectifying_radius;
        GridCoordinate {
            easting: self.false_easting + k0_a * eta,
            northing: self.false_northing + k0_a * (xi - series.rectified_latitude(radians(self.latitude_of_origin))),
        }
    }

    pub fn geographic(&self, point: GridCoordinate) -> GeographicCoordinate {
        let series = KruegerSeries::new(&self.ellipsoid);
        let k0_a = self.scale_factor * series.rectifying_radius;
        let xi = (point.northing - self.false_northing) / k0_a + series.rectified_latitude(radians(self.latitude_of_origin));
        let eta = (point.easting - self.false_easting) / k0_a;
        let mut xi_prime = xi;
        let mut eta_prime = eta;
        for (j, beta) in series.beta.iter().enumerate() {
            let k = 2.0 * (j + 1) as f64;
            xi_prime -= beta * (k * xi).sin() * (k * eta).cosh();
            eta_prime -= beta * (k * xi).cos() * (k * eta).sinh();
        }
        let tau_prime = xi_prime.sin() / (eta_prime.sinh() * eta_prime.sinh() + xi_prime.cos() * xi_prime.cos()).sqrt();
        let lambda = eta_prime.sinh().atan2(xi_prime.cos());
        GeographicCoordinate {
            latitude: degrees(series.geodetic_tangent(tau_prime).atan()),
            longitude: self.central_meridian + degrees(lambda),
        }
    }
}

struct KruegerSeries {
    eccentricity: f64,
    rectifying_radius: f64,
    alpha: [f64; 6],
    beta: [f64; 6],
}

impl KruegerSeries {
    fn new(ellipsoid: &Ellipsoid) -> Self {
        let n = ellipsoid.third_flattening();
        let n2 = n * n;
        let n3 = n2 * n;
        let n4 = n3 * n;
        let n5 = n4 * n;
        let n6 = n5 * n;
        KruegerSeries {
            eccentricity: ellipsoid.eccentricity(),
            rectifying_radius: ellipsoid.semi_major_axis / (1.0 + n) * (1.0 + n2 / 4.0 + n4 / 64.0 + n6 / 256.0),
            alpha: [
                n / 2.0 - 2.0 * n2 / 3.0 + 5.0 * n3 / 16.0 + 41.0 * n4 / 180.0 - 127.0 * n5 / 288.0 + 7891.0 * n6 / 37800.0,
                13.0 * n2 / 48.0 - 3.0 * n3 / 5.0 + 557.0 * n4 / 1440.0 + 281.0 * n5 / 630.0 - 1_983_433.0 * n6 / 1_935_360.0,
                61.0 * n3 / 240.0 - 103.0 * n4 / 140.0 + 15061.0 * n5 / 26880.0 + 167_603.0 * n6 / 181_440.0,
                49561.0 * n4 / 161_280.0 - 179.0 * n5 / 168.0 + 6_601_661.0 * n6 / 7_257_600.0,
                34729.0 * n5 / 80640.0 - 3_418_889.0 * n6 / 1_995_840.0,
                212_378_941.0 * n6 / 319_334_400.0,
            ],
            beta: [
                n / 2.0 - 2.0 * n2 / 3.0 + 37.0 * n3 / 96.0 - n4 / 360.0 - 81.0 * n5 / 512.0 + 96199.0 * n6 / 604_800.0,
                n2 / 48.0 + n3 / 15.0 - 437.0 * n4 / 1440.0 + 46.0 * n5 / 105.0 - 1_118_711.0 * n6 / 3_870_720.0,
                17.0 * n3 / 480.0 - 37.0 * n4 / 840.0 - 209.0 * n5 / 4480.0 + 5569.0 * n6 / 90720.0,
                4397.0 * n4 / 161_280.0 - 11.0 * n5 / 504.0 - 830_251.0 * n6 / 7_257_600.0,
                4583.0 * n5 / 161_280.0 - 108_847.0 * n6 / 3_991_680.0,
                20_648_693.0 * n6 / 638_668_800.0,
            ],
        }
    }

    fn conformal_tangent(&self, tau: f64) -> f64 {
        let e = self.eccentricity;
        let sigma = (e * (e * tau / (1.0 + tau * tau).sqrt()).atanh()).sinh();
        tau * (1.0 + sigma * sigma).sqrt() - sigma * (1.0 + tau * tau).sqrt()
    }

    fn geodetic_tangent(&self, tau_prime: f64) -> f64 {
        let e2 = self.eccentricity * self.eccentricity;
        let mut tau = tau_prime;
        for _ in 0..8 {
            let candidate = self.conformal_tangent(tau);
            let step = (tau_prime - candidate) / (1.0 + candidate * candidate).sqrt() * (1.0 + (1.0 - e2) * tau * tau)
                / ((1.0 - e2) * (1.0 + tau * tau).sqrt());
            tau += step;
            if step.abs() < 1e-15 {
                break;
            }
        }
        tau
    }

    fn rectified_latitude(&self, latitude: f64) -> f64 {
        let xi_prime = self.conformal_tangent(latitude.tan()).atan();
        let mut xi = xi_prime;
        for (j, a) in self.alpha.iter().enumerate() {
            xi += a * (2.0 * (j + 1) as f64 * xi_prime).sin();
        }
        xi
    }
}

pub(crate) fn radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}

pub(crate) fn degrees(radians: f64) -> f64 {
    radians * 180.0 / std::f64::consts::PI
}
