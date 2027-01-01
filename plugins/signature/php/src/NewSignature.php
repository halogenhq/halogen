<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Halogen\Action\Input;
use Illuminate\Support\Arr;

/** A signature that a form gives, as an action's input holds it for `Signature::sign()`. */
final readonly class NewSignature implements Input
{
    private const int MAX_SIGNER = 255;

    /** @param string $upload The token of the picture. */
    public function __construct(public string $signer, public SigningMethod $method, public string $upload) {}

    /**
     * @internal
     *
     * @param  array<array-key, mixed>  $value  One without a problem.
     */
    public static function from(array $value): self
    {
        return new self(trim(Arr::string($value, 'signer')), SigningMethod::from(Arr::string($value, 'method')), Arr::string($value, 'upload'));
    }

    /**
     * @internal What is wrong with the value of a form.
     *
     * @param  array<array-key, mixed>  $value
     */
    public static function problem(array $value): ?string
    {
        $signer = is_string($value['signer'] ?? null) ? trim($value['signer']) : '';
        $method = is_string($value['method'] ?? null) ? SigningMethod::tryFrom($value['method']) : null;
        $upload = $value['upload'] ?? null;

        return match (true) {
            $method === null, ! is_string($upload), $upload === '' => trans()->string('Accept the signature before you save, or clear the name and the box.'),
            $signer === '', mb_strlen($signer) > self::MAX_SIGNER => trans()->string('Type the signer\'s name, in at most 255 characters.'),
            default => null,
        };
    }
}
