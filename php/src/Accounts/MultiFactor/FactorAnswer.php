<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Illuminate\Http\Request;

/**
 * What the user sent to a challenge.
 *
 * @internal
 */
final readonly class FactorAnswer
{
    private function __construct(public string $factor, public string $code, public string $recoveryCode) {}

    public static function from(Request $request): self
    {
        $text = function (string $name) use ($request): string {
            $value = $request->input($name);

            return is_string($value) ? trim($value) : '';
        };

        return new self($text('provider'), $text('code'), $text('recovery_code'));
    }

    /** The field whose error the page shows. */
    public function field(): string
    {
        return $this->recoveryCode === '' ? 'code' : 'recovery_code';
    }

    public function message(): string
    {
        return $this->recoveryCode === '' ? 'auth.multi_factor.challenge.invalid' : 'auth.multi_factor.challenge.invalid_recovery_code';
    }
}
