use flare_im_core_protocol::common::{ImageGroupContent, ImageGroupThumbnail, ImageInfo};
use prost::Message;

#[derive(Clone, PartialEq, Message)]
struct PreviousImageGroup {
    #[prost(message, repeated, tag = "1")]
    images: Vec<ImageInfo>,
    #[prost(string, tag = "2")]
    description: String,
}

// One picture with image_id "full". Tag 4 carries a thumbnail for image index zero.
const PREVIOUS: &[u8] = b"\x0a\x06\x3a\x04full";
const WITH_THUMBNAIL: &[u8] = b"\x0a\x06\x3a\x04full\x22\x09\x12\x07\x3a\x05thumb";

#[test]
fn image_group_thumbnail_survives_new_codec() {
    let group = ImageGroupContent::decode(WITH_THUMBNAIL).unwrap();
    assert_eq!(group.encode_to_vec(), WITH_THUMBNAIL);
    assert_eq!(group.thumbnails[0].image_index, 0);
    assert_eq!(
        group.thumbnails[0].thumbnail.as_ref().unwrap().image_id,
        "thumb"
    );
}

#[test]
fn image_group_previous_and_current_codecs_interoperate() {
    for bytes in [PREVIOUS, WITH_THUMBNAIL] {
        let previous = PreviousImageGroup::decode(bytes).unwrap();
        assert_eq!(previous.images[0].image_id, "full");
        assert_eq!(previous.encode_to_vec(), PREVIOUS);

        let current = ImageGroupContent::decode(bytes).unwrap();
        assert_eq!(current.images[0].image_id, "full");

        // A previous server that decodes and re-encodes strips the unknown field.
        let after_previous_server =
            ImageGroupContent::decode(previous.encode_to_vec().as_slice()).unwrap();
        assert_eq!(after_previous_server.encode_to_vec(), PREVIOUS);
    }
}

#[test]
fn image_group_thumbnail_positions_are_sparse_unique_and_in_bounds() {
    let mut group = ImageGroupContent::decode(WITH_THUMBNAIL).unwrap();
    group
        .images
        .extend([ImageInfo::default(), ImageInfo::default()]);
    group.thumbnails.push(ImageGroupThumbnail {
        image_index: 2,
        thumbnail: Some(ImageInfo::default()),
    });
    assert!(group.has_valid_thumbnails());
    for bad_index in [0, 3, u32::MAX] {
        group.thumbnails[1].image_index = bad_index;
        assert!(!group.has_valid_thumbnails());
    }
    group.thumbnails[1].image_index = 2;
    group.thumbnails[1].thumbnail = None;
    assert!(!group.has_valid_thumbnails());
}
