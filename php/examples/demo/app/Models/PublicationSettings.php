<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Database\Eloquent\Model;

/** The one row of what every title shares, which the Settings page writes. */
#[Table('publication_settings')]
final class PublicationSettings extends Model
{
    protected $attributes = [
        'site_name' => 'The Forge',
        'contact_email' => 'newsroom@example.com',
        'comments_enabled_by_default' => true,
        'lock_version' => 0,
    ];

    public static function current(): self
    {
        return self::query()->first() ?? new self;
    }

    protected function casts(): array
    {
        return ['comments_enabled_by_default' => 'boolean', 'lock_version' => 'integer'];
    }
}
