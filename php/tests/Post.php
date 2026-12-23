<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $title
 * @property int $member_id
 * @property bool $published
 */
#[UsePolicy(PostPolicy::class)]
final class Post extends Model
{
    public $timestamps = false;

    protected $guarded = [];

    protected $attributes = ['published' => false];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['published' => 'boolean'];
    }
}
