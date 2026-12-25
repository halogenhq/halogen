<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Spatie\LaravelSettings\Attributes\ShouldBeEncrypted;
use Spatie\LaravelSettings\Settings;

final class PaymentSettings extends Settings implements Input
{
    public string $provider;

    public Mode $mode = Mode::Test;

    #[ShouldBeEncrypted]
    public ?string $api_key = null;

    #[ShouldBeEncrypted]
    public ?string $webhook_secret = null;

    public ?string $note = 'Paid by card';

    public ?CarbonImmutable $starts_at = null;

    /** @var list<string> */
    public array $countries = [];

    public static function group(): string
    {
        return 'payments';
    }
}
