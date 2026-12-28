<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\PhoneInput as Schema;
use Halogen\Support\PhoneNumbers;
use Illuminate\Database\Eloquent\Model;

/** Takes a phone number, which the column holds in E.164, such as `+842438260199`. */
final class PhoneInput extends Field
{
    use TakesNull;

    private ?string $defaultCountry = null;

    /** @var list<string> */
    private array $only = [];

    private PhoneFormat $format = PhoneFormat::International;

    private Autocomplete $autocomplete = Autocomplete::Tel;

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string $number): self
    {
        return $this->setDefault($number);
    }

    /** The ISO 3166-1 code of the country that a number without a calling code is from, such as `VN`. */
    public function defaultCountry(string $country): self
    {
        $this->defaultCountry = $country;

        return $this;
    }

    /** The countries whose numbers the input takes. */
    public function only(string $country, string ...$others): self
    {
        $this->only = array_values([$country, ...$others]);

        return $this;
    }

    /** How the input shows a number. The column holds E.164 either way. */
    public function format(PhoneFormat $format): self
    {
        $this->format = $format;

        return $this;
    }

    /** What the browser fills in, which is the user's own number unless set. */
    public function autocomplete(Autocomplete $token): self
    {
        $this->autocomplete = $token;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            autocomplete: $this->autocomplete === Autocomplete::Tel ? Absent::Property : $this->autocomplete,
            countries: $this->only ?: Absent::Property,
            defaultCountry: $this->defaultCountry ?? Absent::Property,
            format: $this->format === PhoneFormat::International ? Absent::Property : $this->format,
            nullable: $this->isNullable ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', function (string $attribute, mixed $value, Closure $fail): void {
            $refusal = is_string($value) ? $this->numbers()->refusal($value) : 'validation.phone';
            if ($refusal !== null) {
                $fail(Catalog::current()->message($refusal));
            }
        }];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        return is_string($value) ? $this->numbers()->normalize($value) : $value;
    }

    /** @internal */
    public function problems(): array
    {
        if (! PhoneNumbers::isInstalled()) {
            return ['reads its numbers with a package that is missing: run `composer require giggsey/libphonenumber-for-php-lite`.'];
        }
        $countries = [...$this->only, ...($this->defaultCountry === null ? [] : [$this->defaultCountry])];
        $unknown = array_values(array_unique(array_filter($countries, fn (string $code): bool => ! PhoneNumbers::isCountry($code))));

        return [
            ...array_map(fn (string $code): string => "names [{$code}], which isn't the ISO 3166-1 code of a country with phone numbers.", $unknown),
            ...array_keys(array_filter([
                'offers a country twice.' => array_unique($this->only) !== $this->only,
                "defaults to [{$this->defaultCountry}], which `only()` leaves out." => $this->defaultCountry !== null && $this->only !== [] && ! in_array($this->defaultCountry, $this->only, true),
            ])),
        ];
    }

    private function numbers(): PhoneNumbers
    {
        return new PhoneNumbers($this->defaultCountry, $this->only);
    }
}
