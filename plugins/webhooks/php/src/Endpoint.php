<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * An address that receives the events that it names, for the tenant that it belongs to.
 *
 * @property int $id
 * @property string|null $tenant Its model and key, as `Publication:3`, or null in a panel without tenants.
 * @property string $name
 * @property string $url
 * @property list<string> $events
 * @property string $secret
 * @property bool $is_active
 * @property int $failures How many deliveries in a row failed.
 * @property CarbonImmutable|null $failing_since When the first of them failed.
 * @property CarbonImmutable|null $disabled_at When the plugin turned it off, or null when a user did.
 */
final class Endpoint extends Model
{
    protected $table = 'halogen_webhook_endpoints';

    protected $guarded = [];

    protected $hidden = ['secret'];

    /** @return HasMany<Delivery, $this> */
    public function deliveries(): HasMany
    {
        return $this->hasMany(Delivery::class);
    }

    public function status(): EndpointStatus
    {
        return match (true) {
            $this->is_active => EndpointStatus::On,
            $this->disabled_at === null => EndpointStatus::Off,
            default => EndpointStatus::Failing,
        };
    }

    public function deliver(string $event, string $body): Delivery
    {
        $delivery = new Delivery(['event' => $event, 'status' => DeliveryStatus::Pending, 'attempts' => 0]);
        // Past the cast, which would write the JSON in a form of its own.
        $delivery->setRawAttributes([...$delivery->getAttributes(), 'payload' => $body]);
        $this->deliveries()->save($delivery);

        return $delivery->setRelation('endpoint', $this);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'events' => 'array',
            'secret' => 'encrypted',
            'is_active' => 'boolean',
            'failures' => 'integer',
            'failing_since' => 'immutable_datetime',
            'disabled_at' => 'immutable_datetime',
        ];
    }
}
