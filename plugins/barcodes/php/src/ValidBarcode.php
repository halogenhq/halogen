<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Closure;
use Illuminate\Contracts\Validation\ValidationRule;

/** That a text fits its format, for a request or a column of your own. `Barcode::input()` has the rule already. */
final readonly class ValidBarcode implements ValidationRule
{
    public function __construct(private BarcodeFormat $format) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        $problem = $this->format->problem(is_scalar($value) ? (string) $value : '');
        if ($problem !== null) {
            $fail($problem);
        }
    }
}
