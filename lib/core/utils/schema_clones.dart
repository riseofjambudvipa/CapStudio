import '../database/schemas/project.dart';
import '../database/schemas/word.dart';

/// Centralized, single-source-of-truth cloning functions for the Project and WordSchema
/// object hierarchy, preventing field desynchronization across persistence and history layers.
///
/// Ensures all nested fields (configs, styles, emojis, B-roll overlays) are accurately duplicated
/// during state snapshots, undo/redo tracking, and atomic database persistence.
class SchemaClones {
  const SchemaClones._();

  static WordSchema cloneWord(WordSchema w) {
    return WordSchema()
      ..wordId = w.wordId
      ..text = w.text
      ..start = w.start
      ..end = w.end
      ..type = w.type
      ..emoji = w.emoji
      ..className = w.className
      ..confidence = w.confidence
      ..splitBefore = w.splitBefore
      ..hidden = w.hidden
      ..emojiConfig = cloneEmojiConfig(w.emojiConfig)
      ..soundEffect = w.soundEffect
      ..soundVolume = w.soundVolume
      ..speaker = w.speaker;
  }

  static EmojiConfigSchema? cloneEmojiConfig(EmojiConfigSchema? e) {
    if (e == null) return null;
    return EmojiConfigSchema()
      ..x = e.x
      ..y = e.y
      ..scale = e.scale
      ..speed = e.speed;
  }

  static StyleConfigSchema cloneStyle(StyleConfigSchema s) {
    return StyleConfigSchema()
      ..fontFamily = s.fontFamily
      ..fontWeight = s.fontWeight
      ..textTransform = s.textTransform
      ..color = s.color
      ..fontSize = s.fontSize
      ..top = s.top
      ..left = s.left
      ..highlightBackground = s.highlightBackground
      ..letterSpacing = s.letterSpacing
      ..lineHeight = s.lineHeight;
  }

  static HighlightStyleSchema cloneHighlightStyle(HighlightStyleSchema h) {
    return HighlightStyleSchema()
      ..mainColor = h.mainColor
      ..secondColor = h.secondColor
      ..thirdColor = h.thirdColor;
  }

  static SubtitleConfigSchema cloneSubs(SubtitleConfigSchema s) {
    return SubtitleConfigSchema()
      ..chunkSize = s.chunkSize
      ..chunkLineMaxLength = s.chunkLineMaxLength;
  }

  static VideoSegmentSchema cloneSegment(VideoSegmentSchema s) {
    return VideoSegmentSchema()
      ..start = s.start
      ..end = s.end
      ..isDeleted = s.isDeleted;
  }

  static ProjectConfigSchema cloneConfig(ProjectConfigSchema c) {
    return ProjectConfigSchema()
      ..name = c.name
      ..style = cloneStyle(c.style)
      ..highlightStyle = cloneHighlightStyle(c.highlightStyle)
      ..subs = cloneSubs(c.subs)
      ..animation = c.animation
      ..shadow = c.shadow
      ..stroke = c.stroke
      ..background = c.background
      ..emojiPack = c.emojiPack;
  }

  /// Full deep clone: every word and segment is independently cloned too.
  /// Used where the caller needs a copy with zero shared mutable state
  /// (e.g. before persisting, so a later in-place edit to the live project
  /// can't retroactively alter what was already saved).
  static Project cloneProjectDeep(Project p) {
    final clone = Project()
      ..id = p.id
      ..projectId = p.projectId
      ..name = p.name
      ..videoPath = p.videoPath
      ..duration = p.duration
      ..width = p.width
      ..height = p.height
      ..createdAt = p.createdAt
      ..trimStart = p.trimStart
      ..trimEnd = p.trimEnd
      ..status = p.status
      ..thumbnailPath = p.thumbnailPath
      ..config = cloneConfig(p.config)
      ..words = p.words.map(cloneWord).toList();

    if (p.segments != null) {
      clone.segments = p.segments!.map(cloneSegment).toList();
    }
    return clone;
  }
}
