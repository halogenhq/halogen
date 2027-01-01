<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

/** How a code is drawn, and so which characters it takes. */
enum BarcodeFormat: string
{
    /** Letters without accents, digits and signs. */
    case Code128 = 'code_128';

    /** 13 digits, on most products in a shop. */
    case Ean13 = 'ean_13';

    case Ean8 = 'ean_8';

    /** 12 digits, on products in North America. */
    case UpcA = 'upc_a';

    case UpcE = 'upc_e';

    /** 14 digits, on a box of products. */
    case Itf14 = 'itf_14';

    /** Capital letters, digits, spaces and the signs - . $ / + %. */
    case Code39 = 'code_39';

    case QrCode = 'qr_code';

    case DataMatrix = 'data_matrix';

    /** Why the format can't hold the code, as a validation message, or null where it can. */
    public function problem(string $code): ?string
    {
        $digits = match ($this) {
            self::Ean13 => 13,
            self::Ean8, self::UpcE => 8,
            self::UpcA => 12,
            self::Itf14 => 14,
            default => null,
        };
        if ($digits !== null) {
            return match (true) {
                preg_match("/^[0-9]{{$digits}}$/D", $code) !== 1 => trans()->string('The :attribute field must be :count digits.', ['count' => $digits]),
                $this === self::UpcE && $code[0] > '1' => trans()->string('The :attribute field must start with 0 or 1.'),
                ! self::isChecked($this === self::UpcE ? self::expanded($code) : $code) => trans()->string('The check digit of the :attribute field is wrong. Compare each digit with the code.'),
                default => null,
            };
        }

        return match (true) {
            $this === self::Code128 && preg_match('/^[\x20-\x7e]+$/D', $code) !== 1 => trans()->string('The :attribute field may hold only letters without accents, digits and signs.'),
            $this === self::Code39 && preg_match('~^[0-9A-Z \-.$/+%]+$~D', $code) !== 1 => trans()->string('The :attribute field may hold only capital letters, digits, spaces and the signs - . $ / + %.'),
            $this === self::QrCode && strlen($code) > 2331, $this === self::DataMatrix && strlen($code) > 1554 => trans()->string('The :attribute field is too long for its code.'),
            default => null,
        };
    }

    /** Whether the last digit is the one that GS1's rule gives for the others: every second digit from it counts three times. */
    private static function isChecked(string $digits): bool
    {
        $sum = 0;
        foreach (str_split(strrev($digits)) as $at => $digit) {
            $sum += (int) $digit * ($at % 2 === 0 ? 1 : 3);
        }

        return $sum % 10 === 0;
    }

    /** The UPC-A of a UPC-E, which leaves out four or five zeros and has the check digit of the long one. */
    private static function expanded(string $code): string
    {
        $last = $code[6];
        $middle = match (true) {
            $last <= '2' => substr($code, 1, 2).$last.'0000'.substr($code, 3, 3),
            $last === '3' => substr($code, 1, 3).'00000'.substr($code, 4, 2),
            $last === '4' => substr($code, 1, 4).'00000'.$code[5],
            default => substr($code, 1, 5).'0000'.$last,
        };

        return $code[0].$middle.$code[7];
    }
}
