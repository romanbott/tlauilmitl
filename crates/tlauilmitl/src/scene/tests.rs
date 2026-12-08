use tlajtol_json::JsonValue;

use crate::Camera;
use crate::color::Color;
use crate::decode::{DecodeError, FromJson, JsonPath};
use crate::image::Image;
use crate::light::Light;
use crate::scene::{SceneError, parse_scene};
use crate::surface::{Object, Plane, Sphere, Triangle};
use crate::vec3::Vec3;

fn json(text: &str) -> JsonValue {
    tlajtol_json::parse(text).expect("test JSON should be valid")
}

fn from_json<T: FromJson>(text: &str) -> Result<T, DecodeError> {
    T::from_json(&json(text), &JsonPath::root())
}

#[test]
fn parses_vec3() {
    let vec: Vec3 = from_json(r#"[1, 2, 3]"#).unwrap();
    assert_eq!(
        vec,
        Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
}

#[test]
fn rejects_vec3_wrong_length() {
    let error = from_json::<Vec3>(r#"[1, 2]"#).unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn rejects_vec3_non_number_component() {
    let error = from_json::<Vec3>(r#"[1, "2", 3]"#).unwrap_err();

    assert!(matches!(error, DecodeError::WrongType { .. }));
}

#[test]
fn parses_color() {
    let color: Color = from_json(r#"[0.1, 0.2, 0.3]"#).unwrap();
    assert_eq!(
        color,
        Color {
            r: 0.1,
            g: 0.2,
            b: 0.3
        }
    );
}

#[test]
fn rejects_color_out_of_range() {
    let error = from_json::<Color>(r#"[1.2, 0.5, 0.5]"#).unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn parses_image() {
    let image: Image = from_json(r#"{ "ancho": 4, "alto": 3 }"#).unwrap();
    assert_eq!(image.width, 4);
    assert_eq!(image.height, 3);
}

#[test]
fn rejects_zero_image_width() {
    let error = from_json::<Image>(r#"{ "ancho": 0, "alto": 3 }"#).unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn rejects_missing_image_height() {
    let error = from_json::<Image>(r#"{ "ancho": 4 }"#).unwrap_err();

    assert!(matches!(
        error,
        DecodeError::MissingField { field: "alto", .. }
    ));
}

#[test]
fn parses_light() {
    let light: Light = from_json(r#" { "posicion": [5, 6, 7], "intensidad": 1.0 } "#).unwrap();

    assert_eq!(
        light.position,
        Vec3 {
            x: 5.0,
            y: 6.0,
            z: 7.0
        }
    );
    assert_eq!(light.intensity, 1.0);
}

#[test]
fn rejects_negative_light_intensity() {
    let error = from_json::<Light>(r#"{ "posicion": [0, 0, 0], "intensidad": -1.0 }"#).unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn parses_sphere() {
    let sphere: Sphere =
        from_json(r#"{ "tipo": "esfera", "centro": [0, 0, 0], "radio": 1, "color": [1, 1, 1] }"#)
            .unwrap();
    assert_eq!(
        sphere.center,
        Vec3 {
            x: 0.,
            y: 0.,
            z: 0.
        }
    );

    assert_eq!(sphere.radius, 1.);

    assert_eq!(
        sphere.color,
        Color {
            r: 1.0,
            g: 1.0,
            b: 1.0
        }
    );
}

#[test]
fn parses_plane() {
    let plane: Plane = from_json(
        r#"{
                "tipo": "plano",
                "punto": [1, 2, 3],
                "normal": [0, 1, 0],
                "color": [0.1, 0.2, 0.3]
            }"#,
    )
    .unwrap();
    assert_eq!(
        plane.point,
        Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );

    assert_eq!(
        plane.normal,
        Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    );

    assert_eq!(
        plane.color,
        Color {
            r: 0.1,
            g: 0.2,
            b: 0.3
        }
    );
}

#[test]
fn parses_triangle() {
    let tris: Triangle = from_json(
        r#"{
                "tipo": "triangulo",
                "vertices": [
                [0,0,0],
                [2,0,0],
                [0,2,0]
                ],
                "color": [0.1, 0.2, 0.3]
            }"#,
    )
    .unwrap();

    assert_eq!(tris.a, Vec3::ZERO);
    assert_eq!(tris.b, 2.0 * Vec3::E1);
    assert_eq!(tris.c, 2.0 * Vec3::E2);

    assert_eq!(
        tris.color,
        Color {
            r: 0.1,
            g: 0.2,
            b: 0.3
        }
    );
}

#[test]
fn rejects_zero_plane_normal() {
    let error = from_json::<Plane>(
        r#"{ "tipo": "plano", "punto": [0, 0, 0], "normal": [0, 0, 0], "color": [1, 1, 1] }"#,
    )
    .unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn rejects_missing_plane_normal() {
    let error =
        from_json::<Plane>(r#"{ "tipo": "plano", "punto": [0, 0, 0], "color": [1, 1, 1] }"#)
            .unwrap_err();

    assert!(matches!(
        error,
        DecodeError::MissingField {
            field: "normal",
            ..
        }
    ));
}

#[test]
fn rejects_zero_sphere_radius() {
    let error = from_json::<Sphere>(
        r#"{ "tipo": "esfera", "centro": [0, 0, 0], "radio": 0, "color": [1, 1, 1] }"#,
    )
    .unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn parses_camera() {
    let camera: Camera = from_json(
        r#"{
            "posicion": [0, 1, 3],
            "mira_a": [0, 0, -3],
            "fov": 60
        }"#,
    )
    .unwrap();

    assert_eq!(
        camera.position,
        Vec3 {
            x: 0.,
            y: 1.,
            z: 3.
        }
    );

    assert_eq!(
        camera.look_at,
        Vec3 {
            x: 0.,
            y: 0.,
            z: -3.
        }
    );

    assert_eq!(camera.fov_degrees, 60.);
}

#[test]
fn rejects_camera_with_same_pos_as_look_at() {
    let error = from_json::<Camera>(
        r#"{
            "posicion": [0, 1, 3],
            "mira_a": [0, 1, 3],
            "fov": 60
        }"#,
    )
    .unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

#[test]
fn rejects_camera_with_fov_not_in_range() {
    let error = from_json::<Camera>(
        r#"{
            "posicion": [0, 0, 0],
            "mira_a": [0, 1, 3],
            "fov": 0
        }"#,
    )
    .unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));

    let error = from_json::<Camera>(
        r#"{
            "posicion": [0, 0, 0],
            "mira_a": [0, 1, 3],
            "fov": 181
        }"#,
    )
    .unwrap_err();

    assert!(matches!(error, DecodeError::InvalidValue { .. }));
}

const SAMPLE_SCENE: &str = r#"
    {
        "imagen": { "ancho": 4, "alto": 3 },
        "camara": {
            "posicion": [0, 1, 3],
            "mira_a": [0, 0, -3],
            "fov": 60
        },
        "fondo": [0.6, 0.8, 1.0],
        "luz_ambiental": 0.1,
        "luces": [
            { "posicion": [5, 5, 0], "intensidad": 1.0 }
        ],
        "objetos": [
            {
                "tipo": "esfera",
                "centro": [0, 0, -3],
                "radio": 1,
                "color": [0.9, 0.3, 0.2]
            },
            {
                "tipo": "plano",
                "punto": [0, -1, 0],
                "normal": [0, 1, 0],
                "color": [0.8, 0.8, 0.8]
            }
        ]
    }
    "#;

#[test]
fn parses_spec_like_scene() {
    let scene = parse_scene(SAMPLE_SCENE).expect("sample scene should parse");

    assert_eq!(scene.image.width, 4);
    assert_eq!(scene.image.height, 3);

    assert_eq!(scene.camera.position.x, 0.0);
    assert_eq!(scene.camera.position.y, 1.0);
    assert_eq!(scene.camera.position.z, 3.0);
    assert_eq!(scene.camera.look_at.x, 0.0);
    assert_eq!(scene.camera.look_at.y, 0.0);
    assert_eq!(scene.camera.look_at.z, -3.0);
    assert_eq!(scene.camera.fov_degrees, 60.0);

    assert_eq!(scene.background.r, 0.6);
    assert_eq!(scene.background.g, 0.8);
    assert_eq!(scene.background.b, 1.0);
    assert_eq!(scene.ambient_light, 0.1);

    assert_eq!(scene.lights.len(), 1);
    assert_eq!(scene.lights[0].position.x, 5.0);
    assert_eq!(scene.lights[0].position.y, 5.0);
    assert_eq!(scene.lights[0].position.z, 0.0);
    assert_eq!(scene.lights[0].intensity, 1.0);

    assert_eq!(scene.objects.len(), 2);

    match &scene.objects[0] {
        Object::Sphere(sphere) => {
            assert_eq!(sphere.center.x, 0.0);
            assert_eq!(sphere.center.y, 0.0);
            assert_eq!(sphere.center.z, -3.0);
            assert_eq!(sphere.radius, 1.0);
            assert_eq!(sphere.color.r, 0.9);
            assert_eq!(sphere.color.g, 0.3);
            assert_eq!(sphere.color.b, 0.2);
        }
        _ => panic!("expected a sphere"),
    }

    match &scene.objects[1] {
        Object::Plane(plane) => {
            assert_eq!(plane.point.x, 0.0);
            assert_eq!(plane.point.y, -1.0);
            assert_eq!(plane.point.z, 0.0);
            assert_eq!(plane.normal.x, 0.0);
            assert_eq!(plane.normal.y, 1.0);
            assert_eq!(plane.normal.z, 0.0);
            assert_eq!(plane.color.r, 0.8);
            assert_eq!(plane.color.g, 0.8);
            assert_eq!(plane.color.b, 0.8);
        }
        _ => panic!("expected a plane"),
    }
}

#[test]
fn rejects_malformed_json() {
    let error = match parse_scene(r#"{ "imagen": }"#) {
        Ok(_) => panic!("malformed JSON should fail"),
        Err(error) => error,
    };

    assert!(matches!(&error, DecodeError::Json(_)));
}

#[test]
fn reports_missing_required_field() {
    let error = match parse_scene(r#"{ "imagen": { "ancho": 4, "alto": 3 } }"#) {
        Ok(_) => panic!("missing fields should fail"),
        Err(error) => error,
    };

    match &error {
        DecodeError::MissingField { field, .. } => assert_eq!(*field, "camara"),
        other => panic!("expected MissingField, found {other:?}"),
    }
}

#[test]
fn scene_error_prefixes_file() {
    let error = SceneError::decode(
        std::path::Path::new("scene.json"),
        DecodeError::MissingField {
            path: JsonPath::root(),
            field: "camara",
        },
    );

    assert_eq!(error.file(), std::path::Path::new("scene.json"));
    assert_eq!(
        error.to_string(),
        "scene.json: $: missing required field 'camara'"
    );
}
