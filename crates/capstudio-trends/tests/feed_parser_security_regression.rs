// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_trends::parse_feed_xml;

#[test]
fn feed_parser_avoids_double_unescape_enforces_tag_boundary_and_item_cap() {
    let xml = r#"<rss><channel><item><title2>wrong</title2><title>A &amp;lt; B</title><link>https://example.com/a</link><description>ok</description></item></channel></rss>"#;
    let parsed = parse_feed_xml(xml, 1).expect("valid rss");
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].title, "A &lt; B");

    let mut huge = String::from("<rss><channel>");
    for i in 0..260 {
        huge.push_str(&format!(
            "<item><title>T{i}</title><link>https://example.com/{i}</link><description>d</description></item>"
        ));
    }
    huge.push_str("</channel></rss>");
    assert!(parse_feed_xml(&huge, 1).is_err());
}
