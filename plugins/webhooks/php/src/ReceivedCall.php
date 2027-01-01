<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * A call that the application received and stored, which `ReceivedCalls` reads from Spatie's table.
 *
 * @property string $id
 * @property string $name The sender's in Spatie's configuration.
 * @property string $sender
 * @property bool $is_known Whether the plugin knows the sender, without which it can't process the call again.
 * @property string|null $event
 * @property ReceivedCallStatus $status
 * @property array<array-key, mixed> $payload
 * @property array<string, string> $headers
 * @property string|null $error
 * @property CarbonImmutable $created_at
 */
final class ReceivedCall extends Model
{
    public $incrementing = false;

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'is_known' => 'boolean',
            'status' => ReceivedCallStatus::class,
            'payload' => 'array',
            'headers' => 'array',
            'created_at' => 'immutable_datetime',
        ];
    }
}
