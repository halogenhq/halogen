<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\I18n\Catalogs;
use Halogen\I18n\Translations;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait TakesText
{
    use TakesNull, TrimsText;

    private ?int $minLength = null;

    private ?int $maxLength = null;

    // What the browser checks the whole value against.
    /** @var list<string> */
    private array $patterns = [];

    /** @var list<string> */
    private array $invalidPatterns = [];

    // The rules that read text, which a number's column can't take.
    /** @var list<string> */
    private array $textRules = [];

    private bool $isTranslatable = false;

    /** @var list<string> */
    private array $neededLocales = [];

    /**
     * Keeps a value for each language of the panel's `contentLocale()`, in a column that the panel's translation driver
     * reads. `required()` asks for the first language.
     */
    public function translatable(): static
    {
        $this->isTranslatable = true;

        return $this;
    }

    /** Requires a value in each of these languages, in place of the first. */
    public function requiredLocales(string $locale, string ...$others): static
    {
        $this->neededLocales = array_map(Catalogs::tag(...), [$locale, ...array_values($others)]);

        return $this;
    }

    /** @internal The field of one language, as a change of that language alone shows. */
    public function inOneLanguage(): static
    {
        $field = clone $this;
        $field->isTranslatable = false;
        $field->neededLocales = [];

        return $field;
    }

    /** @internal */
    public function isTranslatable(): bool
    {
        return $this->isTranslatable;
    }

    /** @internal */
    public function neededLocales(): array
    {
        return $this->neededLocales;
    }

    /** @internal */
    public function fill(mixed $value, Model $record): mixed
    {
        return $this->isTranslatable && is_array($value) ? array_map(fn (mixed $one): mixed => parent::fill($one, $record), $value) : parent::fill($value, $record);
    }

    /** @internal */
    public function receive(mixed $value): mixed
    {
        return $this->isTranslatable && is_array($value)
            ? array_map(fn (mixed $one): mixed => parent::receive($one), array_intersect_key($value, Translations::current()->names))
            : parent::receive($value);
    }

    /** @internal */
    public function storeOrBlank(mixed $value): mixed
    {
        return $this->isTranslatable && is_array($value)
            ? array_map(fn (mixed $one): mixed => $this->isLeftBlank($one) ? null : $this->store($one), $value)
            : parent::storeOrBlank($value);
    }

    /** @internal */
    public function encode(mixed $value): mixed
    {
        return $this->isTranslatable && ! is_string($value) ? (object) (is_array($value) ? $value : []) : parent::encode($value);
    }

    protected function toDefault(mixed $value): mixed
    {
        $first = $this->isTranslatable && ! is_array($value) ? Translations::current()->first() : null;

        return $first === null ? parent::toDefault($value) : [$first => $value];
    }

    /** @return list<string> */
    private function translationProblems(): array
    {
        if (! $this->isTranslatable) {
            return $this->neededLocales === [] ? [] : ['has requiredLocales() without translatable().'];
        }

        return array_keys(array_filter([
            'is translatable(), which only a field of the resource\'s record is.' => $this->isInput(),
            'is translatable(), and unique() and exists() can\'t compare a value across its languages. Remove them.' => $this->lookups !== [],
        ]));
    }

    public function minLength(int $length): static
    {
        $this->minLength = $length;

        return $this;
    }

    public function maxLength(int $length): static
    {
        $this->maxLength = $length;

        return $this;
    }

    /** Takes exactly this many characters. */
    public function length(int $length): static
    {
        return $this->minLength($length)->maxLength($length);
    }

    /**
     * Takes a text that the pattern matches, as in `regex('^[a-z0-9]+(?:-[a-z0-9]+)*$')`. Write it without delimiters and
     * anchor it, since the browser checks the whole value against it too.
     */
    public function regex(string $pattern): static
    {
        return $this->addTextRule('regex', ['regex', $this->compiled($pattern)], $pattern);
    }

    /** Refuses a text that the pattern matches. Write it without delimiters. */
    public function notRegex(string $pattern): static
    {
        return $this->addTextRule('notRegex', ['not_regex', $this->compiled($pattern)]);
    }

    /** Takes letters alone, of any script. */
    public function alpha(): static
    {
        return $this->addTextRule('alpha', ['alpha'], '^[\p{L}\p{M}]+$');
    }

    public function alphaNum(): static
    {
        return $this->addTextRule('alphaNum', ['alpha_num'], '^[\p{L}\p{M}\p{N}]+$');
    }

    /** Takes letters, digits, dashes and underscores. */
    public function alphaDash(): static
    {
        return $this->addTextRule('alphaDash', ['alpha_dash'], '^[\p{L}\p{M}\p{N}_\-]+$');
    }

    public function ascii(): static
    {
        return $this->addTextRule('ascii', ['ascii']);
    }

    public function uuid(): static
    {
        return $this->addTextRule('uuid', ['uuid'], '^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$');
    }

    public function ulid(): static
    {
        return $this->addTextRule('ulid', ['ulid']);
    }

    public function ip(): static
    {
        return $this->addTextRule('ip', ['ip']);
    }

    public function ipv4(): static
    {
        return $this->addTextRule('ipv4', ['ipv4']);
    }

    public function ipv6(): static
    {
        return $this->addTextRule('ipv6', ['ipv6']);
    }

    public function macAddress(): static
    {
        return $this->addTextRule('macAddress', ['mac_address']);
    }

    public function json(): static
    {
        return $this->addTextRule('json', ['json']);
    }

    /** Takes a color such as `#f59e0b`. */
    public function hexColor(): static
    {
        return $this->addTextRule('hexColor', ['hex_color'], '^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$');
    }

    public function startsWith(string $prefix, string ...$others): static
    {
        return $this->addTextRule('startsWith', ['starts_with', $prefix, ...array_values($others)]);
    }

    public function endsWith(string $suffix, string ...$others): static
    {
        return $this->addTextRule('endsWith', ['ends_with', $suffix, ...array_values($others)]);
    }

    public function doesntStartWith(string $prefix, string ...$others): static
    {
        return $this->addTextRule('doesntStartWith', ['doesnt_start_with', $prefix, ...array_values($others)]);
    }

    public function doesntEndWith(string $suffix, string ...$others): static
    {
        return $this->addTextRule('doesntEndWith', ['doesnt_end_with', $suffix, ...array_values($others)]);
    }

    /** Takes one of these values alone. A select does without it. */
    public function oneOf(string $value, string ...$others): static
    {
        $this->addRule(['in', $value, ...array_values($others)]);

        return $this;
    }

    public function notOneOf(string $value, string ...$others): static
    {
        $this->addRule(['not_in', $value, ...array_values($others)]);

        return $this;
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        if (! is_string($value) || $this->isWriteOnly()) {
            return $value;
        }

        return $this->cleaned($value);
    }

    /** @internal Whether the field writes a text whose length nothing limits. */
    public function takesAnyLength(): bool
    {
        return $this->maxLength === null && ! $this->isWriteOnly();
    }

    /** @return list<string|Closure> */
    private function lengthRules(bool $isNumber): array
    {
        $bounds = array_filter(['min' => $this->minLength, 'max' => $this->maxLength], is_int(...));
        if (! $isNumber) {
            return array_map(fn (string $rule, int $length): string => "{$rule}:{$length}", array_keys($bounds), $bounds);
        }

        // Laravel bounds the number rather than its digits.
        return $bounds === [] ? [] : [function (string $attribute, mixed $value, Closure $fail) use ($bounds): void {
            $length = is_scalar($value) ? mb_strlen((string) $value) : 0;
            foreach ($bounds as $rule => $bound) {
                if ($rule === 'min' ? $length < $bound : $length > $bound) {
                    $fail($this->refusal(RuleKind::from($rule), [$rule => $bound], '.string'));
                }
            }
        }];
    }

    private function pattern(string ...$others): ?string
    {
        $patterns = [...$this->patterns, ...$others];

        return match (count($patterns)) {
            0 => null,
            1 => $patterns[0],
            default => implode('', array_map(fn (string $pattern): string => "(?=(?:{$pattern})$)", $patterns)).'.*',
        };
    }

    /** @return list<string> */
    private function patternProblems(): array
    {
        return array_map(fn (string $pattern): string => "has the pattern [{$pattern}], which PHP can't read. Write it without delimiters.", $this->invalidPatterns);
    }

    /** @param list<string> $rule */
    private function addTextRule(string $setter, array $rule, ?string $pattern = null): static
    {
        $this->addRule($rule);
        $this->textRules[] = "{$setter}()";
        if ($pattern !== null) {
            $this->patterns[] = $pattern;
        }

        return $this;
    }

    private function compiled(string $pattern): string
    {
        // A delimiter that no pattern holds.
        $expression = "\x01{$pattern}\x01uD";
        if (@preg_match($expression, '') === false || preg_match('~^/.*/[a-zA-Z]*$~sD', $pattern) === 1) {
            $this->invalidPatterns[] = $pattern;
        }

        return $expression;
    }
}
