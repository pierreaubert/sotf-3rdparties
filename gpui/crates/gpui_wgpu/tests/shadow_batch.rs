#![cfg(feature = "headless-qa")]

use gpui::{
    Bounds, ContentMask, Corners, DevicePixels, Hsla, PlatformHeadlessRenderer, Point, Quad,
    ScaledPixels, Scene, Shadow, Size,
};
use gpui_wgpu::WgpuHeadlessRenderer;

#[test]
fn multiple_shadows_batch_renders_without_stride_corruption() {
    let size = Size {
        width: DevicePixels(256),
        height: DevicePixels(160),
    };
    let Some(mut renderer) = WgpuHeadlessRenderer::try_new(size, false) else {
        eprintln!("skipping shadow_batch: no headless WGPU adapter available");
        return;
    };

    let viewport = Bounds::new(
        Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
        Size::new(ScaledPixels(256.0), ScaledPixels(160.0)),
    );
    let mask = ContentMask { bounds: viewport };
    let white = Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: 1.0,
    };
    let shadow_color = Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: 0.25,
    };
    let radii = Corners::all(ScaledPixels(12.0));

    let mut scene = Scene::default();
    scene.insert_primitive(Quad {
        order: 0,
        bounds: viewport,
        content_mask: mask,
        background: white.into(),
        ..Default::default()
    });

    // Two cards with two drop shadows each (like `.shadow_sm()`), batched together,
    // plus one inset shadow on a third card.
    let drop_cards = [
        Bounds::new(
            Point::new(ScaledPixels(16.0), ScaledPixels(20.0)),
            Size::new(ScaledPixels(64.0), ScaledPixels(100.0)),
        ),
        Bounds::new(
            Point::new(ScaledPixels(96.0), ScaledPixels(20.0)),
            Size::new(ScaledPixels(64.0), ScaledPixels(100.0)),
        ),
    ];
    for card in drop_cards {
        for blur in [4.0_f32, 2.0_f32] {
            let shadow_bounds = Bounds::new(
                Point::new(card.origin.x, ScaledPixels(card.origin.y.0 + 2.0)),
                card.size,
            );
            scene.insert_primitive(Shadow {
                order: 1,
                blur_radius: ScaledPixels(blur),
                bounds: shadow_bounds,
                corner_radii: radii,
                content_mask: mask,
                color: shadow_color,
                element_bounds: card,
                element_corner_radii: radii,
                inset: 0,
                pad: 0,
            });
        }
    }
    let inset_card = Bounds::new(
        Point::new(ScaledPixels(176.0), ScaledPixels(20.0)),
        Size::new(ScaledPixels(64.0), ScaledPixels(100.0)),
    );
    let inset_hole = Bounds::new(
        Point::new(ScaledPixels(184.0), ScaledPixels(28.0)),
        Size::new(ScaledPixels(48.0), ScaledPixels(84.0)),
    );
    scene.insert_primitive(Shadow {
        order: 1,
        blur_radius: ScaledPixels(4.0),
        bounds: inset_hole,
        corner_radii: Corners::all(ScaledPixels(6.0)),
        content_mask: mask,
        color: shadow_color,
        element_bounds: inset_card,
        element_corner_radii: radii,
        inset: 1,
        pad: 0,
    });
    scene.finish();

    let image = renderer
        .render_scene_to_image(&scene, size)
        .expect("headless render should succeed");

    // All inputs are achromatic (white + black alpha); any misaligned stride reads
    // geometry floats as HSLA and produces bright chroma (e.g. cyan).
    for (x, y, pixel) in image.enumerate_pixels() {
        let [r, g, b, _] = pixel.0;
        let chroma = r.max(g).max(b) - r.min(g).min(b);
        assert!(
            chroma <= 2,
            "unexpected chromatic pixel at ({x}, {y}): {:?} (possible Shadow struct mismatch)",
            pixel.0
        );
    }

    // Both drop-shadow cards should darken the pixels just below their bottom edge.
    let card1_shadow = image.get_pixel(48, 122).0[0];
    let card2_shadow = image.get_pixel(128, 122).0[0];
    assert!(
        card1_shadow < 245,
        "card 1 drop shadow missing: {card1_shadow}"
    );
    assert!(
        card2_shadow < 245,
        "card 2 drop shadow missing: {card2_shadow}"
    );

    // The inset shadow should darken near its inner edge and stay clean outside.
    let inset_edge = image.get_pixel(178, 70).0[0];
    let inset_outside = image.get_pixel(172, 70).0[0];
    assert!(inset_edge < 245, "inset shadow edge missing: {inset_edge}");
    assert_eq!(inset_outside, 255, "inset shadow leaked outside element");
}
