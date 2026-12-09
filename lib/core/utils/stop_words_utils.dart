// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

/// Multilingual Stop Words and Grammatical Function Words Engine.
///
/// Filters out pronouns, auxiliary verbs, prepositions, conjunctions, articles,
/// and low-information conversational particles across global languages so that
/// contextual AI/heuristic enhancements (emojis, SFX, B-roll queries) only anchor
/// to meaningful, concrete content words (nouns, action verbs, punchy adjectives).
class StopWordsUtils {
  StopWordsUtils._();

  /// Normalized check whether a word is a grammatical stop word, pronoun, or particle.
  static bool isStopWord(String? word) {
    if (word == null) return true;
    final clean = word.toLowerCase().replaceAll(RegExp(r'[^\p{L}\p{N}]', unicode: true), '').trim();
    if (clean.length <= 2) return true; // Single/double letter particles
    return kStopWords.contains(clean);
  }

  /// Exhaustive universal multilingual stop words across major world languages.
  static const Set<String> kStopWords = {
    'and', 'the', 'for', 'not', 'but', 'all', 'are', 'can',
    'did', 'you', 'was', 'were', 'been', 'being', 'have', 'has',
    'had', 'having', 'does', 'doing', 'would', 'should', 'could', 'will',
    'shall', 'might', 'must', 'ought', 'they', 'them', 'their', 'theirs',
    'themselves', 'this', 'that', 'these', 'those', 'which', 'whom', 'whose',
    'what', 'where', 'when', 'why', 'how', 'with', 'from', 'about',
    'into', 'over', 'after', 'under', 'above', 'through', 'between', 'among',
    'during', 'without', 'before', 'against', 'along', 'around', 'behind', 'below',
    'beside', 'down', 'onto', 'towards', 'upon', 'there', 'here', 'then',
    'than', 'just', 'only', 'very', 'also', 'even', 'today', 'yesterday',
    'tomorrow', 'always', 'never', 'ever', 'still', 'already', 'again', 'really',
    'much', 'more', 'most', 'little', 'less', 'least', 'well', 'younger',
    'older', 'some', 'any', 'each', 'every', 'either', 'neither', 'both',
    'half', 'such', 'same', 'other', 'another', 'because', 'since', 'while',
    'although', 'though', 'unless', 'until', 'whereas', 'whether', 'said', 'says',
    'saying', 'went', 'gone', 'going', 'came', 'come', 'coming', 'made',
    'make', 'making', 'took', 'take', 'taking', 'gave', 'give', 'giving',
    'told', 'tell', 'telling', 'know', 'knew', 'knowing', 'think', 'thought',
    'thinking', 'seem', 'seemed', 'seeming', 'want', 'wanted', 'wanting', 'need',
    'needed', 'needing', 'feel', 'felt', 'feeling', 'yeah', 'yep', 'nope',
    'okay', 'sure', 'fine', 'thing', 'things',
    // Common linking verbs, motion verbs & weak modifiers (prevent false-positive emoji matches)
    'turn', 'turns', 'turned', 'turning',
    'start', 'starts', 'started', 'starting',
    'begin', 'begins', 'began', 'beginning',
    'keep', 'keeps', 'kept', 'keeping',
    'let', 'lets', 'putting', 'puts', 'put',
    'get', 'gets', 'got', 'getting',
    'see', 'sees', 'saw', 'seeing',
    'try', 'tries', 'tried', 'trying',
    'use', 'uses', 'used', 'using',
    'find', 'finds', 'found', 'finding',
    'show', 'shows', 'showed', 'showing',
    'work', 'works', 'worked', 'working',
    'call', 'calls', 'called', 'calling',
    'ask', 'asks', 'asked', 'asking',
    'talk', 'talks', 'talked', 'talking',
    'leave', 'leaves', 'left', 'leaving',
    'move', 'moves', 'moved', 'moving',
    'happen', 'happens', 'happened', 'happening',
    'bring', 'brings', 'brought', 'bringing',
    'run', 'runs', 'ran', 'running',
    'hold', 'holds', 'held', 'holding',
    'become', 'became', 'becoming', 'becomes',
    'new', 'old', 'big', 'small', 'great', 'real', 'true', 'nice',
    'back', 'next', 'last', 'few', 'many', 'eventually',
    'approach', 'approaches', 'different', 'sharing',
    'que', 'para', 'con',
    'por', 'como', 'pero', 'mas', 'sobre', 'este', 'esta', 'estos',
    'estas', 'aquel', 'aquella', 'aquellos', 'aquellas', 'esto', 'eso', 'aquello',
    'donde', 'quien', 'cual', 'cuando', 'porque', 'desde', 'hasta', 'hacia',
    'entre', 'durante', 'mediante', 'contra', 'segun', 'sin', 'tras', 'ellos',
    'ellas', 'nosotros', 'nosotras', 'vosotros', 'vosotras', 'usted', 'ustedes', 'mismo',
    'misma', 'mismos', 'mismas', 'otro', 'otra', 'otros', 'otras', 'todo',
    'toda', 'todos', 'todas', 'mucho', 'mucha', 'muchos', 'muchas', 'poco',
    'poca', 'pocos', 'pocas', 'tanto', 'tanta', 'tantos', 'tantas', 'estaba',
    'estaban', 'estuvo', 'estuvieron', 'habia', 'habian', 'tenia', 'tenian', 'fueron',
    'fuiste', 'somos', 'erais', 'seran', 'hacer', 'hizo', 'les', 'des',
    'dans', 'pour', 'avec', 'sur', 'par', 'mais', 'comme', 'sont',
    'cette', 'ces', 'celui', 'celle', 'ceux', 'celles', 'dont', 'lequel',
    'laquelle', 'lesquels', 'lesquelles', 'quand', 'pourquoi', 'comment', 'depuis', 'jusque',
    'vers', 'pendant', 'contre', 'selon', 'sans', 'sous', 'chez', 'apres',
    'avant', 'eux', 'elles', 'nous', 'vous', 'meme', 'memes', 'autre',
    'autres', 'tout', 'toute', 'tous', 'toutes', 'beaucoup', 'etait', 'etaient',
    'avaient', 'avoir', 'etre', 'faire', 'faisait', 'faites', 'disait', 'alors',
    'der', 'die', 'das', 'dem', 'den', 'ein', 'eine', 'einer',
    'einem', 'einen', 'eines', 'und', 'oder', 'aber', 'denn', 'doch',
    'weil', 'wenn', 'dass', 'mit', 'von', 'aus', 'nach', 'bei',
    'seit', 'durch', 'fur', 'ohne', 'gegen', 'um', 'unter', 'uber',
    'vor', 'hinter', 'neben', 'zwischen', 'wahrend', 'trotz', 'wegen', 'ich',
    'du', 'er', 'sie', 'es', 'wir', 'ihr', 'ihnen', 'mein',
    'dein', 'sein', 'unser', 'euer', 'dieser', 'diese', 'dieses', 'jene',
    'jener', 'jenes', 'welcher', 'welche', 'welches', 'wer', 'wen', 'wem',
    'wessen', 'wann', 'warum', 'wieso', 'wohin', 'woher', 'war', 'waren',
    'hatte', 'hatten', 'wurde', 'wurden', 'haben', 'werden', 'gemacht', 'aur',
    'lekin', 'parantu', 'magar', 'kyunki', 'isliye', 'jaisa', 'waise', 'kaise',
    'kahan', 'kab', 'kyun', 'kya', 'kaun', 'kisko', 'kisse', 'iska',
    'uski', 'unka', 'hamaara', 'tumhaara', 'aapse', 'humse', 'unse', 'inse',
    'saath', 'bina', 'andar', 'baahar', 'upar', 'neeche', 'aage', 'peeche',
    'pehle', 'baad', 'hoga', 'hogi', 'hote', 'hoti', 'tha', 'thi',
    'raha', 'rahi', 'rahe', 'gaya', 'gayi', 'gaye', 'karna', 'kiya',
    'karte', 'karti', 'jaise', 'aise', 'vaise', 'bhi', 'tak', 'sirf',
    'lekar', 'dekar', 'wala', 'wali', 'wale', 'matlab', 'yaani', 'com',
    'estes', 'aquele', 'aquela', 'aqueles', 'aquelas', 'isso', 'aquilo', 'onde',
    'quem', 'qual', 'quando', 'ate', 'segundo', 'sem', 'apos', 'eles',
    'elas', 'nos', 'voces', 'mesmo', 'mesma', 'outro', 'outra', 'outros',
    'outras', 'muito', 'muita', 'estava', 'estavam', 'tinha', 'tinham', 'foram',
    'fazer', 'feito', 'dizer', 'disse', 'per', 'tra', 'fra', 'sopra',
    'sotto', 'contro', 'questo', 'questa', 'questi', 'queste', 'quello', 'quella',
    'quelli', 'quelle', 'dove', 'perche', 'loro', 'noi', 'voi', 'stesso',
    'stessa', 'altro', 'altra', 'altri', 'altre', 'tutto', 'tutta', 'tutti',
    'tutte', 'molto', 'molta', 'era', 'erano', 'aveva', 'avevano', 'stato',
    'stata', 'stati', 'state', 'fare', 'fatto', 'это', 'этот', 'эта',
    'эти', 'тот', 'та', 'те', 'как', 'так', 'что', 'где',
    'куда', 'откуда', 'когда', 'почему', 'зачем', 'кто', 'кого', 'кому',
    'кем', 'чем', 'для', 'без', 'до', 'из', 'к', 'на',
    'по', 'о', 'об', 'от', 'перед', 'при', 'через', 'над',
    'под', 'между', 'был', 'была', 'были', 'было', 'будет', 'будут',
    'есть', 'быть', 'иметь', 'сказал',
  };
}
