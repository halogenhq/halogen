<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * One try of a delivery, with the start of the answer.
 *
 * @property int $id
 * @property string $delivery_id
 * @property int $number
 * @property int|null $response_status
 * @property string|null $response_body
 * @property string|null $error
 * @property int $duration_ms
 * @property CarbonImmutable $created_at
 */
final class DeliveryAttempt extends Model
{
    public const null UPDATED_AT = null;

    protected $table = 'halogen_webhook_attempts';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['number' => 'integer', 'response_status' => 'integer', 'duration_ms' => 'integer', 'created_at' => 'immutable_datetime'];
    }
}
