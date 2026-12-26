<?php

declare(strict_types=1);

namespace App\Settings;

use Halogen\Action\Input;
use Spatie\LaravelSettings\Settings;

/** What every title shares, which the Settings page writes. */
final class PublicationSettings extends Settings implements Input
{
    public string $site_name;

    public ?string $tagline;

    public string $contact_email;

    public bool $comments_enabled_by_default;

    public ?string $structured_data;

    public static function group(): string
    {
        return 'publication';
    }
}
