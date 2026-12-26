<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Form\RequiredWith;
use Halogen\I18n\PanelTranslator;
use Illuminate\Contracts\Translation\Translator;
use Illuminate\Contracts\Validation\Rule;
use Illuminate\Translation\PotentiallyTranslatedString;
use ReflectionFunction;

/**
 * A closure as a rule that holds no validator. Laravel's own holds the one that holds it, so a long-running worker would
 * keep both, with the request's application, until PHP looks for cycles.
 *
 * @internal
 */
class ClosureRule implements Rule
{
    /** @var array<PotentiallyTranslatedString> */
    private array $refusals = [];

    final public function __construct(private readonly Closure $check) {}

    /**
     * @param  array<string, mixed>  $rules  As a validator takes them.
     * @return array<string, mixed>
     */
    public static function in(array $rules): array
    {
        return array_map(static fn (mixed $of): mixed => is_array($of) ? array_map(self::of(...), $of) : self::of($of), $rules);
    }

    /**
     * @param  string  $attribute
     * @param  mixed  $value
     */
    public function passes($attribute, $value): bool
    {
        $this->refusals = [];
        ($this->check)($attribute, $value, function (string $key, ?string $message = null): PotentiallyTranslatedString {
            $refusal = new PotentiallyTranslatedString($message ?? $key, new PanelTranslator(app(Translator::class)));
            if ($message === null) {
                $this->refusals[] = $refusal;
            } else {
                $this->refusals[$key] = $refusal;
            }

            return $refusal;
        });

        return $this->refusals === [];
    }

    /** @return array<string> */
    public function message(): array
    {
        return array_map(strval(...), $this->refusals);
    }

    private static function of(mixed $rule): mixed
    {
        return match (true) {
            $rule instanceof RequiredWith, $rule instanceof RelatedValueRule => new ImplicitClosureRule($rule->validate(...)),
            // Laravel gives a closure with a fourth parameter the validator.
            $rule instanceof Closure && (new ReflectionFunction($rule))->getNumberOfParameters() <= 3 => new self($rule),
            default => $rule,
        };
    }
}
