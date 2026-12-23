<?php

declare(strict_types=1);

namespace Halogen\Support;

use libphonenumber\NumberParseException;
use libphonenumber\PhoneNumberFormat;
use libphonenumber\PhoneNumberUtil;

/**
 * The numbers that a phone input takes, by libphonenumber's numbering plans.
 *
 * @internal
 */
final readonly class PhoneNumbers
{
    /** @param list<string> $only */
    public function __construct(public ?string $defaultCountry = null, public array $only = []) {}

    public static function isInstalled(): bool
    {
        return class_exists(PhoneNumberUtil::class);
    }

    /** The number in E.164, or the text without the space around it where the input refuses it. */
    public function normalize(string $text): string
    {
        [$number, $refusal] = $this->read($text);

        return $refusal === null ? $number : trim($text);
    }

    /** The key of the message that words why the input refuses the text. */
    public function refusal(string $text): ?string
    {
        return $this->read($text)[1];
    }

    public static function isCountry(string $code): bool
    {
        return in_array($code, PhoneNumberUtil::getInstance()->getSupportedRegions(), true);
    }

    /** @return array{string, ?string} */
    private function read(string $text): array
    {
        $util = PhoneNumberUtil::getInstance();
        try {
            $number = $util->parse($text, $this->defaultCountry);
        } catch (NumberParseException) {
            return ['', 'validation.phone'];
        }

        return match (true) {
            ! $util->isValidNumber($number) => ['', 'validation.phone'],
            (string) $number->getExtension() !== '' => ['', 'validation.phone_extension'],
            $this->only !== [] && ! in_array($util->getRegionCodeForNumber($number), $this->only, true) => ['', 'validation.phone_country'],
            default => [$util->format($number, PhoneNumberFormat::E164), null],
        };
    }
}
