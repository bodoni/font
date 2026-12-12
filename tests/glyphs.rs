#[macro_use]
mod support;

mod adobe_blank {
    use crate::support::{Fixture, setup};

    #[test]
    fn a() {
        let font = &mut setup(Fixture::AdobeBlank)[0];
        let glyph = ok!(ok!(font.glyph('a')));
        assert_eq!(glyph.len(), 0);
    }
}

mod adobe_vf_prototype {
    use font::axes::Type;
    use font::opentype::truetype::Tag;

    use crate::support::{Fixture, close, setup, trace};

    #[test]
    fn equal_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let position = [(Type::Weight, 250.0), (Type::Other(Tag(*b"CNTR")), 80.0)];
        let glyph = ok!(ok!(font.glyph_at('=', &position)));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (492.24, 219.86),
            ( 37.76, 219.86),
            ( 37.76, 249.69),
            (492.24, 249.69),
            (492.24, 219.86),
            (492.24, 419.86),
            ( 37.76, 419.86),
            ( 37.76, 449.69),
            (492.24, 449.69),
            (492.24, 419.86),
        ]));
    }

    #[test]
    fn greater_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let position = [(Type::Weight, 300.0), (Type::Other(Tag(*b"CNTR")), 40.0)];
        let glyph = ok!(ok!(font.glyph_at('>', &position)));
        assert_eq!(glyph.len(), 1);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (467.85, 347.55),
            (467.85, 318.97),
            ( 81.61,  89.49),
            ( 63.39, 120.36),
            (437.00, 339.89),
            (437.00, 326.63),
            ( 63.39, 546.75),
            ( 81.61, 577.61),
            (467.85, 347.55),
        ]));
    }

    #[test]
    fn metrics_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let contrast = Type::Other(Tag(*b"CNTR"));
        let one = [(Type::Weight, 250.0), (contrast.clone(), 80.0)];
        let other = [(Type::Weight, 300.0), (contrast.clone(), 40.0)];
        let another = [(Type::Weight, 900.0), (contrast.clone(), 0.0)];
        #[rustfmt::skip]
        let cases = [
            ('.', one.clone(), 300.00, (111.05, -10.61, 188.95, 65.90), (111.05, 111.05)),
            ('=', one.clone(), 530.00, (37.76, 219.86, 492.24, 449.69), (37.76, 37.76)),
            ('>', other.clone(), 530.00, (63.39, 89.49, 467.85, 577.61), (63.39, 62.15)),
            ('v', other.clone(), 496.89, (-5.92, -6.00, 492.82, 471.63), (-5.92, 4.08)),
            ('v', another.clone(), 536.00, (-10.00, 0.00, 531.00, 487.00), (-10.00, 5.00)),
        ];
        for (character, position, advance_width, bounding_box, side_bearings) in cases {
            let glyph = ok!(ok!(font.glyph_at(character, &position)));
            assert!(
                (glyph.advance_width - advance_width).abs() < 0.01,
                "{character}"
            );
            let (one, other) = (glyph.bounding_box, bounding_box);
            assert!(
                close(
                    &[(one.0, one.1), (one.2, one.3)],
                    &[(other.0, other.1), (other.2, other.3)]
                ),
                "{character}"
            );
            assert!(
                close(&[glyph.side_bearings], &[side_bearings]),
                "{character}"
            );
        }
    }

    #[test]
    fn period_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let position = [(Type::Weight, 250.0), (Type::Other(Tag(*b"CNTR")), 80.0)];
        let glyph = ok!(ok!(font.glyph_at('.', &position)));
        assert_eq!(glyph.len(), 1);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (150.00, -10.61),
            (122.00,   1.23),
            (111.05,  27.54),
            (122.00,  54.85),
            (150.00,  65.90),
            (178.00,  54.85),
            (188.95,  27.54),
            (178.00,   1.23),
            (150.00, -10.61),
        ]));
    }

    #[test]
    fn space_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let position = [(Type::Weight, 900.0), (Type::Other(Tag(*b"CNTR")), 100.0)];
        let glyph = ok!(ok!(font.glyph_at(' ', &position)));
        assert_eq!(glyph.len(), 0);
        assert_eq!(ok!(ok!(font.glyph(' '))).advance_width, 234.0);
        assert_eq!(glyph.advance_width, 206.0);
    }

    #[test]
    fn v_at_position() {
        let font = &mut setup(Fixture::AdobeVFPrototype)[0];
        let position = [(Type::Weight, 300.0), (Type::Other(Tag(*b"CNTR")), 40.0)];
        let glyph = ok!(ok!(font.glyph_at('v', &position)));
        assert_eq!(glyph.len(), 3);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (417.87, 435.11),
            (404.39, 435.11),
            (308.10, 445.27),
            (308.10, 471.63),
            (492.82, 471.63),
            (492.82, 445.27),
            (417.87, 435.11),
            ( 48.09, 471.63),
            (106.36, 471.63),
            (269.74,  35.71),
            (244.26,  14.96),
            (407.57, 471.63),
            (442.76, 471.63),
            (263.72,  -6.00),
            (237.00,  -6.00),
            ( 48.09, 471.63),
            ( 99.90, 435.28),
            ( 86.42, 435.28),
            ( -5.92, 445.27),
            ( -5.92, 471.63),
            (206.23, 471.63),
            (206.23, 445.27),
            ( 99.90, 435.28),
        ]));
    }
}

mod monte_carlo {
    use crate::support::{Fixture, setup, trace};

    #[test]
    fn i() {
        let font = &mut setup(Fixture::MonteCarlo)[0];
        let glyph = ok!(ok!(font.glyph('i')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            (102.0,  -6.0),
            ( 61.0,  12.5),
            ( 48.0,  58.0),
            ( 49.5,  74.5),
            ( 53.0,  92.0),
            ( 87.5, 181.5),
            (133.0, 270.0),
            (157.0, 301.5),
            (181.0, 315.5),
            (212.0, 326.0),
            (222.0, 329.0),
            (233.0, 331.0),
            (192.5, 283.0),
            (148.0, 206.0),
            (122.5, 148.0),
            (101.0,  88.0),
            ( 91.0,  44.0),
            ( 96.0,  17.0),
            (112.0,   9.0),
            (144.5,  21.0),
            (172.0,  46.0),
            (213.5, 101.0),
            (252.0, 165.0),
            (257.0, 169.0),
            (261.0, 163.0),
            (259.0, 155.0),
            (221.0,  89.0),
            (172.0,  27.0),
            (141.5,   4.0),
            (102.0,  -6.0),

            (224.2497 , 387.49524),
            (205.34991, 395.37015),
            (198.0    , 413.74493),
            (209.54987, 439.46964),
            (234.74957, 451.5445 ),
            (253.64935, 444.19458),
            (260.99927, 425.2948 ),
            (249.9744 , 399.5701 ),
            (224.2497 , 387.49524),
        ]);
    }
}

mod noto_serif_thai {
    use font::axes::Type;

    use crate::support::{Fixture, close, setup, trace};

    #[test]
    fn ko_kai_at_position() {
        let font = &mut setup(Fixture::NotoSerifThai)[0];
        let position = [(Type::Weight, 650.0), (Type::Width, 90.0)];
        let glyph = ok!(ok!(font.glyph_at('ก', &position)));
        assert_eq!(glyph.len(), 1);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (393.12,  -6.00),
            (393.12, 372.00),
            (368.09, 479.00),
            (290.43, 512.19),
            (215.59, 485.09),
            (190.01, 404.76),
            (265.25, 366.35),
            (284.78, 352.79),
            (290.30, 336.19),
            (281.98, 314.19),
            (219.48, 290.12),
            (200.56, 213.24),
            (200.56,   0.00),
            ( 74.98,   0.00),
            ( 74.98, 216.00),
            ( 97.17, 298.19),
            (167.89, 344.19),
            (167.89, 348.00),
            ( 66.70, 379.00),
            ( 62.93, 403.10),
            ( 61.86, 421.38),
            (123.21, 522.69),
            (290.38, 559.38),
            (460.82, 514.98),
            (518.70, 383.00),
            (518.70,  56.96),
            (466.90,  -6.00),
            (393.12,  -6.00),
        ]));
    }

    #[test]
    fn metrics_at_position() {
        let font = &mut setup(Fixture::NotoSerifThai)[0];
        let position = [(Type::Weight, 650.0), (Type::Width, 90.0)];
        #[rustfmt::skip]
        let cases = [
            ('ก', position.clone(), 592.00, (61.86, -6.00, 518.70, 559.38), (61.86, 73.31)),
            ('"', position.clone(), 465.51, (61.99, 449.90, 403.46, 714.00), (61.99, 62.04)),
        ];
        for (character, position, advance_width, bounding_box, side_bearings) in cases {
            let glyph = ok!(ok!(font.glyph_at(character, &position)));
            assert!(
                (glyph.advance_width - advance_width).abs() < 0.01,
                "{character}"
            );
            let (one, other) = (glyph.bounding_box, bounding_box);
            assert!(
                close(
                    &[(one.0, one.1), (one.2, one.3)],
                    &[(other.0, other.1), (other.2, other.3)]
                ),
                "{character}"
            );
            assert!(
                close(&[glyph.side_bearings], &[side_bearings]),
                "{character}"
            );
        }
    }

    #[test]
    fn quote_double_at_position() {
        let font = &mut setup(Fixture::NotoSerifThai)[0];
        let position = [(Type::Weight, 650.0), (Type::Width, 90.0)];
        let glyph = ok!(ok!(font.glyph_at('"', &position)));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            (102.31, 449.90),
            ( 61.99, 714.00),
            (201.89, 714.00),
            (161.57, 449.90),
            (102.31, 449.90),
            (303.88, 449.90),
            (263.56, 714.00),
            (403.46, 714.00),
            (363.14, 449.90),
            (303.88, 449.90),
        ]));
    }
}

mod numans {
    use crate::support::{Fixture, setup, trace};

    #[test]
    fn a() {
        let font = &mut setup(Fixture::Numans)[0];
        let glyph = ok!(ok!(font.glyph('a')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            ( 238.5,   62.5),
            ( 123.0,  317.5),
            ( 241.5,  572.5),
            ( 573.0,  666.0),
            ( 922.0,  666.0),
            ( 922.0,  676.0),
            ( 614.0,  983.0),
            ( 450.5,  937.0),
            ( 358.0,  819.0),
            ( 334.0,  799.0),
            ( 205.0,  799.0),
            ( 184.0,  819.0),
            ( 316.0, 1042.0),
            ( 614.0, 1126.0),
            ( 979.0, 1008.5),
            (1106.0,  676.0),
            (1106.0,   20.0),
            (1085.0,    0.0),
            ( 973.0,    0.0),
            ( 950.0,   20.0),
            ( 932.0,  133.0),
            ( 879.0,   80.5),
            ( 797.0,   26.0),
            ( 553.0,  -31.0),
            ( 238.5,   62.5),

            ( 307.0,  317.0),
            ( 373.5,  165.0),
            ( 563.0,  113.0),
            ( 690.5,  135.5),
            ( 791.5,  188.5),
            ( 862.0,  251.0),
            ( 907.5,  304.5),
            ( 922.0,  328.0),
            ( 922.0,  522.0),
            ( 573.0,  522.0),
            ( 307.0,  317.0),
        ]);
    }
}

mod source_serif {
    use crate::support::{Fixture, setup, trace};

    #[test]
    fn from_a_to_z() {
        let font = &mut setup(Fixture::SourceSerif)[0];
        for code in b'a'..=b'z' {
            ok!(ok!(font.glyph(code as char)));
        }
    }

    #[test]
    fn o() {
        let font = &mut setup(Fixture::SourceSerif)[0];
        let glyph = ok!(ok!(font.glyph('o')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            (274.0, 445.0),
            (409.0, 236.0),
            (274.0,  30.0),
            (140.0, 236.0),
            (274.0, 445.0),

            (274.0, 491.0),
            ( 45.0, 237.0),
            (274.0, -15.0),
            (504.0, 237.0),
            (274.0, 491.0),
        ]);
    }

    #[test]
    fn r() {
        let font = &mut setup(Fixture::SourceSerif)[0];
        let glyph = ok!(ok!(font.glyph('r')));
        assert_eq!(glyph.bounding_box, (34.0, 0.0, 412.0, 491.0));
        assert_eq!(glyph.side_bearings, (34.0, 11.0));
    }
}

mod open_sans {
    use crate::support::{Fixture, setup, trace};

    #[test]
    fn a_ring() {
        let font = &mut setup(Fixture::OpenSans)[0];
        let glyph = ok!(ok!(font.glyph('å')));
        assert_eq!(glyph.len(), 4);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            ( 639.0, 1116.0),
            ( 803.0, 1066.5),
            ( 915.0,  924.0),
            ( 926.0,  924.0),
            ( 993.0, 1096.0),
            (1120.0, 1096.0),
            ( 887.0,    0.0),
            ( 754.0,    0.0),
            ( 780.0,  209.0),
            ( 772.0,  209.0),
            ( 395.0,  -20.0),
            ( 177.0,   79.0),
            (  98.0,  350.0),
            ( 169.0,  736.0),
            ( 365.0, 1015.0),
            ( 639.0, 1116.0),
            ( 449.0,  119.0),
            ( 642.0,  211.5),
            ( 798.0,  452.5),
            ( 858.0,  750.0),
            ( 802.0,  914.0),
            ( 655.0,  975.0),
            ( 461.5,  889.0),
            ( 321.0,  656.0),
            ( 270.0,  346.0),
            ( 317.0,  175.5),
            ( 449.0,  119.0),

            ( 951.0, 1456.0),
            ( 891.0, 1299.0),
            ( 732.0, 1241.0),
            ( 572.0, 1298.5),
            ( 513.0, 1454.0),
            ( 575.0, 1606.5),
            ( 732.0, 1665.0),
            ( 892.0, 1608.0),
            ( 951.0, 1456.0),
            ( 847.0, 1454.0),
            ( 815.0, 1538.0),
            ( 732.0, 1569.0),
            ( 650.0, 1538.0),
            ( 617.0, 1454.0),
            ( 646.5, 1369.5),
            ( 732.0, 1339.0),
            ( 815.0, 1369.5),
            ( 847.0, 1454.0),
        ]);
    }

    #[test]
    fn copyright() {
        let font = &mut setup(Fixture::OpenSans)[0];
        let glyph = ok!(ok!(font.glyph('©')));
        assert_eq!(glyph.bounding_box, (139.0, -20.0, 1642.0, 1483.0));
        assert_eq!(glyph.side_bearings, (139.0, 62.0));
    }

    #[test]
    fn from_a_to_z() {
        let font = &mut setup(Fixture::OpenSans)[0];
        for code in b'a'..(b'z' + 1) {
            ok!(ok!(font.glyph(code as char)));
        }
    }

    #[test]
    fn o() {
        let font = &mut setup(Fixture::OpenSans)[0];
        let glyph = ok!(ok!(font.glyph('o')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            ( 643.0, 1110.0),
            ( 943.0,  997.5),
            (1053.0,  688.0),
            ( 981.0,  333.0),
            ( 786.0,   75.0),
            ( 508.0,  -16.0),
            ( 207.0,   97.0),
            (  98.0,  406.0),
            ( 171.0,  763.5),
            ( 368.0, 1020.5),
            ( 643.0, 1110.0),

            ( 879.0,  711.0),
            ( 816.5,  897.5),
            ( 647.0,  969.0),
            ( 451.5,  895.0),
            ( 317.5,  689.5),
            ( 270.0,  397.0),
            ( 333.5,  194.5),
            ( 516.0,  123.0),
            ( 703.0,  196.0),
            ( 832.5,  403.5),
            ( 879.0,  711.0),
        ]);
    }

    #[test]
    fn slash() {
        let font = &mut setup(Fixture::OpenSans)[0];
        let glyph = ok!(ok!(font.glyph('/')));
        assert_eq!(glyph.len(), 1);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            (893.0, 1462.0),
            ( 80.0,    0.0),
            (-94.0,    0.0),
            (719.0, 1462.0),
            (893.0, 1462.0),
        ]);
    }
}

mod vesper_libre {
    use crate::support::{Fixture, setup, trace};

    #[test]
    fn a() {
        let font = &mut setup(Fixture::VesperLibre)[0];
        let glyph = ok!(ok!(font.glyph('a')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            ( 68.0, 241.0),
            (102.0, 389.0),
            (218.0, 475.0),
            (364.5, 512.0),
            (531.0, 524.0),
            (611.0, 521.0),
            (611.0, 575.0),
            (590.5, 742.5),
            (510.0, 851.0),
            (454.5, 869.0),
            (382.0, 875.0),
            (315.0, 868.0),
            (281.0, 686.0),
            (220.0, 671.0),
            (166.5, 686.0),
            (121.0, 726.0),
            (103.0, 779.0),
            (187.0, 879.0),
            (305.5, 928.0),
            (436.5, 962.5),
            (530.0, 975.0),
            (729.0, 894.0),
            (790.0, 674.0),
            (790.0, 192.0),
            (869.0, 129.5),
            (963.0,  93.0),
            (951.0,  35.0),
            (835.5,  -6.5),
            (723.0, -25.0),
            (687.5,  59.0),
            (638.0, 132.0),
            (562.0,  62.5),
            (443.5,   0.0),
            (326.0, -25.0),
            (180.0,  15.5),
            ( 95.0, 117.0),
            ( 68.0, 241.0),

            (356.0, 112.0),
            (390.0, 106.0),
            (501.5, 124.5),
            (611.0, 165.0),
            (611.0, 458.0),
            (440.0, 433.0),
            (327.0, 394.5),
            (271.0, 357.0),
            (252.0, 291.0),
            (266.5, 219.0),
            (305.0, 151.5),
            (356.0, 112.0),
        ]);
    }

    #[test]
    fn ellipsis() {
        let font = &mut setup(Fixture::VesperLibre)[0];
        let glyph = ok!(ok!(font.glyph('…')));
        assert_eq!(glyph.len(), 3);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            (358.0,   1.0),
            (298.0, -10.0),
            (216.0,  -0.5),
            (163.0,  25.0),
            (150.0,  85.0),
            (161.0, 170.0),
            (187.0, 223.0),
            (246.0, 235.0),
            (330.0, 224.0),
            (384.0, 198.0),
            (396.0, 143.0),
            (384.5,  56.5),
            (358.0,   1.0),

            (806.0,   1.0),
            (746.0, -10.0),
            (664.0,  -0.5),
            (611.0,  25.0),
            (598.0,  85.0),
            (609.0, 170.0),
            (635.0, 223.0),
            (694.0, 235.0),
            (778.0, 224.0),
            (832.0, 198.0),
            (844.0, 143.0),
            (832.5,  56.5),
            (806.0,   1.0),

            (1255.0,   1.0),
            (1195.0, -10.0),
            (1113.0,  -0.5),
            (1060.0,  25.0),
            (1047.0,  85.0),
            (1058.0, 170.0),
            (1084.0, 223.0),
            (1143.0, 235.0),
            (1227.0, 224.0),
            (1281.0, 198.0),
            (1293.0, 143.0),
            (1281.5,  56.5),
            (1255.0,   1.0),
        ]);
    }
}

mod zen_loop {
    use crate::support::{Fixture, close, setup, trace};

    #[test]
    fn d() {
        let font = &mut setup(Fixture::ZenLoop)[0];
        let glyph = ok!(ok!(font.glyph('d')));
        assert_eq!(glyph.len(), 2);
        #[rustfmt::skip]
        assert_eq!(&trace(&glyph), &vec![
            (228.0,   0.0),
            (238.0,  10.0),
            (238.0, 703.0),
            (228.0, 713.0),
            (217.0, 703.0),
            (217.0, 438.0),
            (145.0, 482.0),
            ( 86.5, 450.5),
            ( 51.5, 364.5),
            ( 40.0, 239.0),
            ( 51.5, 113.0),
            ( 86.5,  26.5),
            (145.0,  -5.0),
            (217.0,  39.0),
            (217.0,  10.0),
            (228.0,   0.0),

            (145.0, 461.0),
            (184.0, 446.0),
            (217.0, 404.0),
            (217.0,  74.0),
            (184.0,  31.0),
            (145.0,  16.0),
            ( 98.5,  45.0),
            ( 71.0, 124.5),
            ( 62.0, 239.0),
            ( 71.0, 353.0),
            ( 98.5, 432.0),
            (145.0, 461.0),
        ]);
    }

    #[test]
    fn multiply() {
        let font = &mut setup(Fixture::ZenLoop)[0];
        let glyph = ok!(ok!(font.glyph('×')));
        assert_eq!(glyph.len(), 1);
        #[rustfmt::skip]
        assert!(close(&trace(&glyph), &[
            ( 53.64, 392.79),
            ( 54.35, 407.64),
            ( 68.49, 407.64),
            (222.64, 253.49),
            (376.78, 407.64),
            (390.93, 407.64),
            (391.63, 392.79),
            (237.49, 238.65),
            (391.63,  84.50),
            (391.63,  70.36),
            (376.78,  69.65),
            (222.64, 223.80),
            ( 68.49,  69.65),
            ( 53.64,  70.36),
            ( 53.64,  84.50),
            (207.79, 238.65),
            ( 53.64, 392.79),
        ]));
    }
}
