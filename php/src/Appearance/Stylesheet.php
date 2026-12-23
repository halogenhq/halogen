<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use RuntimeException;

/**
 * What a stylesheet sets, loads and selects. It skips what doesn't parse, as a browser does.
 *
 * @phpstan-type Token array{string, string}
 * @phpstan-type Rule array{selectors: list<string>, declarations: array<string, string>}
 *
 * @internal
 */
final class Stylesheet
{
    private const string TOKENS = <<<'REGEX'
        ~/\*(?:[^*]++|\*(?!/))*+(?:\*/|\z)
        |\s++(*MARK:space)
        |(?:"(?:\\.|[^"\\]++)*+"?|'(?:\\.|[^'\\]++)*+'?)(*MARK:string)
        |url\(\s*+(?:"(?:\\.|[^"\\]++)*+"|'(?:\\.|[^'\\]++)*+'|(?:\\.|[^)\\]++)*+)\s*+\)?(*MARK:url)
        |[+-]?(?:\d++(?:\.\d++)?|\.\d++)(?:%|(?:[-_a-z\x80-\xff]|\\.)(?:[-\w\x80-\xff]|\\.)*+)?(*MARK:number)
        |@(?:[-\w\x80-\xff]|\\.)++(*MARK:at)
        |\#(?:[-\w\x80-\xff]|\\.)++(*MARK:hash)
        |(?:[-_a-z\x80-\xff]|\\.)(?:[-\w\x80-\xff]|\\.)*+\((*MARK:function)
        |(?:[-_a-z\x80-\xff]|\\.)(?:[-\w\x80-\xff]|\\.)*+(*MARK:name)
        |.(*MARK:mark)~Axsi
        REGEX;

    // Those whose arguments are selectors too.
    private const array SELECTOR_FUNCTIONS = ['is(', 'not(', 'where(', 'has(', 'host(', 'host-context('];

    /** @var list<Rule> Those outside any other block, such as a media query's, with their selectors without whitespace and quotes. */
    public private(set) array $rules = [];

    /** @var list<string> The custom properties that any block sets. */
    public private(set) array $properties = [];

    /** @var list<array{string, 'font-src'|'img-src'|'style-src'}> Each URL, with the directive of the policy that its load asks. */
    public private(set) array $loads = [];

    /** @var list<array{'attribute'|'class'|'element'|'id', string}> What the selectors of any block name of the page. */
    public private(set) array $selected = [];

    /** @var list<Token> */
    private array $tokens = [];

    private int $at = 0;

    private function __construct() {}

    public static function parse(string $css): self
    {
        $sheet = new self;
        // One match at a time: a renderer's stylesheet has 100,000 tokens, and a list of their matches takes over 100 MB.
        for ($at = 0; $at < strlen($css); $at += strlen($found[0])) {
            if (preg_match(self::TOKENS, $css, $found, offset: $at) !== 1) {
                throw new RuntimeException("The stylesheet can't be read at byte {$at}: ".preg_last_error_msg().'.');
            }
            $kind = $found['MARK'] ?? null;
            if ($kind !== null) {
                $sheet->tokens[] = [$kind === 'mark' ? $found[0] : $kind, $found[0]];
            }
        }
        $sheet->block('style', isNested: false);

        return $sheet;
    }

    /**
     * Reads the items of the stylesheet, or those of a block up to its closing brace.
     *
     * @param  'font-face'|'keyframes'|'style'  $kind
     * @return array<string, string> The custom properties that the block sets itself.
     */
    private function block(string $kind, bool $isNested): array
    {
        $declarations = [];
        while (isset($this->tokens[$this->at])) {
            switch ($this->tokens[$this->at][0]) {
                case 'space':
                case ';':
                    $this->at++;
                    break;
                case '}':
                    $this->at++;
                    if ($isNested) {
                        return $declarations;
                    }
                    break;
                case 'at':
                    $this->atRule();
                    break;
                default:
                    $declarations = [...$declarations, ...$this->item($kind, $isNested)];
            }
        }

        return $declarations;
    }

    /** @return list<Token> The tokens up to the first of the ends outside any brackets, which stays to be read. */
    private function until(string ...$ends): array
    {
        [$start, $depth] = [$this->at, 0];
        for (; isset($this->tokens[$this->at]); $this->at++) {
            $kind = $this->tokens[$this->at][0];
            if ($depth === 0 && in_array($kind, $ends, true)) {
                break;
            }
            $depth = max(0, $depth + self::nesting($kind));
        }

        return array_slice($this->tokens, $start, $this->at - $start);
    }

    private static function nesting(string $kind): int
    {
        return match ($kind) {
            '(', '[', '{', 'function' => 1,
            ')', ']', '}' => -1,
            default => 0,
        };
    }

    private function opensBlock(): bool
    {
        if (($this->tokens[$this->at][0] ?? '') !== '{') {
            return false;
        }
        $this->at++;

        return true;
    }

    private function atRule(): void
    {
        $name = strtolower(self::unescape(substr($this->tokens[$this->at++][1], 1)));
        $prelude = $this->until('{', ';', '}');
        if ($this->opensBlock()) {
            $this->block($name === 'font-face' ? $name : (str_ends_with($name, 'keyframes') ? 'keyframes' : 'style'), isNested: true);
        } elseif ($name === 'import') {
            [$kind, $text] = self::withoutSpace($prelude)[0] ?? ['', ''];
            if ($kind === 'url' || $kind === 'string') {
                $this->loads[] = [self::address($kind, $text), 'style-src'];
            }
        }
    }

    /**
     * @param  'font-face'|'keyframes'|'style'  $kind
     * @return array<string, string>
     */
    private function item(string $kind, bool $isNested): array
    {
        // A custom property's value may hold a block of its own.
        if ($isNested && str_starts_with(self::declared(array_slice($this->tokens, $this->at, 3)) ?? '', '--')) {
            return $this->declare($this->until(';', '}'), $kind);
        }
        $prelude = $isNested ? $this->until('{', ';', '}') : $this->until('{');
        if (! $this->opensBlock()) {
            return $this->declare($prelude, $kind);
        }
        // A keyframe's `from` names no element.
        if ($kind !== 'keyframes') {
            $this->select($prelude);
        }
        $declarations = $this->block($kind, isNested: true);
        if (! $isNested) {
            $this->rules[] = ['selectors' => explode(',', self::read(preg_replace('/[\s\'"]+/', '', self::source($prelude)))), 'declarations' => $declarations];
        }

        return [];
    }

    /** @param list<Token> $tokens Null where they start with no declaration. */
    private static function declared(array $tokens): ?string
    {
        return ($tokens[0][0] ?? '') === 'name' && (self::withoutSpace(array_slice($tokens, 1))[0][0] ?? '') === ':'
            ? self::unescape($tokens[0][1])
            : null;
    }

    /**
     * @param  list<Token>  $tokens
     * @return array<string, string>
     */
    private function declare(array $tokens, string $kind): array
    {
        $name = self::declared($tokens);
        if ($name === null) {
            return [];
        }
        $value = array_slice(self::withoutSpace(array_slice($tokens, 1)), 1);
        $directive = $kind === 'font-face' && strtolower($name) === 'src' ? 'font-src' : 'img-src';
        foreach ($value as $at => [$token, $text]) {
            if ($token === 'url') {
                $this->loads[] = [self::address($token, $text), $directive];
            } elseif ($token === 'function' && strtolower($text) === 'src(') {
                [$inside, $address] = self::withoutSpace(array_slice($value, $at + 1))[0] ?? ['', ''];
                if ($inside === 'string') {
                    $this->loads[] = [self::address($inside, $address), $directive];
                }
            }
        }
        if (! str_starts_with($name, '--')) {
            return [];
        }
        $this->properties[] = $name;

        return [$name => self::read(preg_replace('/\s*+!\s*+important\z/i', '', self::source($value)))];
    }

    /** @param list<Token> $prelude */
    private function select(array $prelude): void
    {
        $before = '';
        for ($at = 0; $at < count($prelude); $at++) {
            [$kind, $text] = $prelude[$at];
            if ($kind === 'name' && $before !== ':') {
                $this->selected[] = [$before === '.' ? 'class' : 'element', self::unescape($text)];
            } elseif ($kind === 'hash') {
                $this->selected[] = ['id', self::unescape(substr($text, 1))];
            } elseif ($kind === '[') {
                [$inside, $name] = self::withoutSpace(array_slice($prelude, $at + 1))[0] ?? ['', ''];
                if ($inside === 'name') {
                    $this->selected[] = ['attribute', self::unescape($name)];
                }
                $at = self::closing($prelude, $at);
            } elseif ($kind === 'function' && ! in_array(strtolower($text), self::SELECTOR_FUNCTIONS, true)) {
                $at = self::closing($prelude, $at);
            }
            $before = $kind === 'space' ? $before : $kind;
        }
    }

    /**
     * @param  list<Token>  $tokens
     * @return int The index of the bracket that closes the one at `$open`, or the last.
     */
    private static function closing(array $tokens, int $open): int
    {
        $depth = 0;
        for ($at = $open; $at < count($tokens); $at++) {
            $depth += self::nesting($tokens[$at][0]);
            if ($depth === 0) {
                return $at;
            }
        }

        return count($tokens) - 1;
    }

    /**
     * @param  list<Token>  $tokens
     * @return list<Token>
     */
    private static function withoutSpace(array $tokens): array
    {
        return ($tokens[0][0] ?? '') === 'space' ? array_slice($tokens, 1) : $tokens;
    }

    /** @param list<Token> $tokens */
    private static function source(array $tokens): string
    {
        return trim(implode('', array_column($tokens, 1)));
    }

    private static function address(string $kind, string $text): string
    {
        $text = $kind === 'url' ? trim(self::read(preg_replace('/^url\(|\)\z/i', '', $text))) : $text;

        return self::unescape(in_array($text[0] ?? '', ['"', "'"], true) ? substr($text, 1, -1) : $text);
    }

    private static function unescape(string $text): string
    {
        return self::read(preg_replace_callback('/\\\\(?:([0-9a-f]{1,6})\s?|(.))/si', fn (array $found): string => $found[1] !== '' ? mb_chr((int) hexdec($found[1])) ?: '' : ($found[2] === "\n" ? '' : $found[2]), $text));
    }

    /** @param string|null $text What a function of preg answered: null is its error, and an empty text would pass every check. */
    private static function read(?string $text): string
    {
        return $text ?? throw new RuntimeException("The stylesheet can't be read: ".preg_last_error_msg().'.');
    }
}
