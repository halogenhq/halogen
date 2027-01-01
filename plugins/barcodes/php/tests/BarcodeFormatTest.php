<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\BarcodeFormat;
use PHPUnit\Framework\Attributes\DataProvider;

final class BarcodeFormatTest extends TestCase
{
    #[DataProvider('codes')]
    public function test_a_format_takes_its_own_codes(BarcodeFormat $format, string $code, ?string $problem): void
    {
        $this->assertSame($problem, $format->problem($code));
    }

    /** @return list<array{BarcodeFormat, string, ?string}> */
    public static function codes(): array
    {
        $check = 'The check digit of the :attribute field is wrong. Compare each digit with the code.';

        return [
            [BarcodeFormat::Ean13, '4006381333931', null],
            [BarcodeFormat::Ean13, '4006381333932', $check],
            [BarcodeFormat::Ean13, '400638133393', 'The :attribute field must be 13 digits.'],
            [BarcodeFormat::Ean13, "4006381333931\n", 'The :attribute field must be 13 digits.'],
            [BarcodeFormat::Ean8, '96385074', null],
            [BarcodeFormat::Ean8, '96385075', $check],
            [BarcodeFormat::UpcA, '036000291452', null],
            [BarcodeFormat::UpcA, '036000291453', $check],
            [BarcodeFormat::UpcE, '01234565', null],
            [BarcodeFormat::UpcE, '04252614', null],
            [BarcodeFormat::UpcE, '01234566', $check],
            [BarcodeFormat::UpcE, '21234565', 'The :attribute field must start with 0 or 1.'],
            [BarcodeFormat::Itf14, '15400141288763', null],
            [BarcodeFormat::Itf14, '15400141288764', $check],
            [BarcodeFormat::Code128, 'PN-204 / a', null],
            [BarcodeFormat::Code128, 'Café', 'The :attribute field may hold only letters without accents, digits and signs.'],
            [BarcodeFormat::Code39, 'PN-204 $', null],
            [BarcodeFormat::Code39, 'pn-204', 'The :attribute field may hold only capital letters, digits, spaces and the signs - . $ / + %.'],
            [BarcodeFormat::QrCode, str_repeat('a', 2331), null],
            [BarcodeFormat::QrCode, str_repeat('a', 2332), 'The :attribute field is too long for its code.'],
            [BarcodeFormat::DataMatrix, 'Tiếng Việt', null],
            [BarcodeFormat::DataMatrix, str_repeat('a', 1555), 'The :attribute field is too long for its code.'],
        ];
    }
}
