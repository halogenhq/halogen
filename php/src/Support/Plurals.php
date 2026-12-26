<?php

declare(strict_types=1);

namespace Halogen\Support;

use Doctrine\Inflector\Inflector;
use Doctrine\Inflector\InflectorFactory;
use Doctrine\Inflector\Rules\Pattern;
use Doctrine\Inflector\Rules\Patterns;
use Doctrine\Inflector\Rules\Ruleset;
use Doctrine\Inflector\Rules\Substitution;
use Doctrine\Inflector\Rules\Substitutions;
use Doctrine\Inflector\Rules\Transformation;
use Doctrine\Inflector\Rules\Transformations;
use Doctrine\Inflector\Rules\Word;

/**
 * The plurals that `contract/README.md` asks for in place of Laravel's, since a slug and a label read the same in every
 * language. The tables are those of https://github.com/plurals/pluralize at 36f03cd, whose licence is in
 * `LICENSE-pluralize`.
 *
 * @internal
 */
final class Plurals
{
    private const array IRREGULAR = [
        'i' => 'we', 'me' => 'us', 'he' => 'they', 'she' => 'they', 'them' => 'them', 'myself' => 'ourselves',
        'yourself' => 'yourselves', 'itself' => 'themselves', 'herself' => 'themselves', 'himself' => 'themselves',
        'themself' => 'themselves', 'is' => 'are', 'was' => 'were', 'has' => 'have', 'this' => 'these',
        'that' => 'those', 'my' => 'our', 'its' => 'their', 'his' => 'their', 'her' => 'their', 'echo' => 'echoes',
        'dingo' => 'dingoes', 'volcano' => 'volcanoes', 'tornado' => 'tornadoes', 'torpedo' => 'torpedoes',
        'genus' => 'genera', 'viscus' => 'viscera', 'stigma' => 'stigmata', 'stoma' => 'stomata',
        'dogma' => 'dogmata', 'lemma' => 'lemmata', 'schema' => 'schemata', 'anathema' => 'anathemata',
        'ox' => 'oxen', 'axe' => 'axes', 'die' => 'dice', 'yes' => 'yeses', 'foot' => 'feet', 'eave' => 'eaves',
        'goose' => 'geese', 'tooth' => 'teeth', 'quiz' => 'quizzes', 'human' => 'humans', 'proof' => 'proofs',
        'carve' => 'carves', 'valve' => 'valves', 'looey' => 'looies', 'thief' => 'thieves', 'groove' => 'grooves',
        'pickaxe' => 'pickaxes', 'passerby' => 'passersby', 'canvas' => 'canvases',
    ];

    private const array UNCOUNTABLE = [
        'adulthood', 'advice', 'agenda', 'aid', 'aircraft', 'alcohol', 'ammo', 'analytics', 'anime', 'athletics',
        'audio', 'bison', 'blood', 'bream', 'buffalo', 'butter', 'carp', 'cash', 'chassis', 'chess', 'clothing',
        'cod', 'commerce', 'cooperation', 'corps', 'debris', 'diabetes', 'digestion', 'elk', 'energy', 'equipment',
        'excretion', 'expertise', 'firmware', 'flounder', 'fun', 'gallows', 'garbage', 'graffiti', 'hardware',
        'headquarters', 'health', 'herpes', 'highjinks', 'homework', 'housework', 'information', 'jeans', 'justice',
        'kudos', 'labour', 'literature', 'machinery', 'mackerel', 'mail', 'media', 'mews', 'moose', 'music', 'mud',
        'manga', 'news', 'only', 'personnel', 'pike', 'plankton', 'pliers', 'police', 'pollution', 'premises',
        'rain', 'research', 'rice', 'salmon', 'scissors', 'series', 'sewage', 'shambles', 'shrimp', 'software',
        'staff', 'swine', 'tennis', 'traffic', 'transportation', 'trout', 'tuna', 'wealth', 'welfare', 'whiting',
        'wildebeest', 'wildlife', 'you',
        'pok[eé]mon', '.*[^aeiou]ese', '.*deer', '.*fish', '.*measles', '.*o[iu]s', '.*pox', '.*sheep',
    ];

    // The first that matches wins.
    private const array RULES = [
        '^thou$' => 'you',
        '(m)[ae]n$' => '$1en',
        'eaux$' => '$0',
        '(child)(?:ren)?$' => '$1ren',
        '(pe)(?:rson|ople)$' => '$1ople',
        '\b((?:tit)?m|l)(?:ice|ouse)$' => '$1ice',
        '(matr|cod|mur|sil|vert|ind|append)(?:ix|ex)$' => '$1ices',
        '(x|ch|ss|sh|zz)$' => '$1es',
        '([^ch][ieo][ln])ey$' => '$1ies',
        '([^aeiouy]|qu)y$' => '$1ies',
        '(?:(kni|wi|li)fe|(ar|l|ea|eo|oa|hoo)f)$' => '$1$2ves',
        'sis$' => 'ses',
        '(apheli|hyperbat|periheli|asyndet|noumen|phenomen|criteri|organ|prolegomen|hedr|automat)(?:a|on)$' => '$1a',
        '(agend|addend|millenni|dat|extrem|bacteri|desiderat|strat|candelabr|errat|ov|symposi|curricul|automat|quor)(?:a|um)$' => '$1a',
        '(her|at|gr)o$' => '$1oes',
        '(seraph|cherub)(?:im)?$' => '$1im',
        '(alumn|alg|vertebr)(?:a|ae)$' => '$1ae',
        '(alumn|syllab|vir|radi|nucle|fung|cact|stimul|termin|bacill|foc|uter|loc|strat)(?:us|i)$' => '$1i',
        '([^l]ias|[aeiou]las|[ejzr]as|[iu]am)$' => '$1',
        '(e[mn]u)s?$' => '$1s',
        '(alias|[^aou]us|t[lm]as|gas|ris)$' => '$1es',
        '(ax|test)is$' => '$1es',
        '([^aeiou]ese)$' => '$1',
        '[^\x00-\x7F]$' => '$0',
        '(?<!s)$' => 's',
    ];

    private static ?Inflector $inflector = null;

    public static function of(string $word): string
    {
        return self::inflector()->pluralize($word);
    }

    private static function inflector(): Inflector
    {
        return self::$inflector ??= InflectorFactory::create()->withPluralRules(new Ruleset(
            new Transformations(...array_map(
                fn (string $pattern, string $replacement): Transformation => new Transformation(new Pattern($pattern), $replacement),
                array_keys(self::RULES),
                self::RULES,
            )),
            new Patterns(...array_map(fn (string $pattern): Pattern => new Pattern($pattern), [...self::UNCOUNTABLE, ...self::IRREGULAR])),
            new Substitutions(...array_map(
                fn (string $one, string $several): Substitution => new Substitution(new Word($one), new Word($several)),
                array_keys(self::IRREGULAR),
                self::IRREGULAR,
            )),
        ), reset: true)->build();
    }
}
