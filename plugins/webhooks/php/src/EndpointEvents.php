<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\Types\Type;

/**
 * The events that a webhook asks for, of those that the application declares.
 *
 * @extends RelatedValue<Endpoint, list<string>>
 *
 * @implements OffersOptions<Endpoint>
 */
final class EndpointEvents extends RelatedValue implements OffersOptions
{
    public function __construct(private readonly Webhooks $plugin) {}

    public function cast(): string
    {
        return 'array';
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->string());
    }

    public function load(Collection $records): iterable
    {
        return $records->mapWithKeys(fn (Endpoint $webhook): array => [$webhook->id => $webhook->events]);
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $stored = $record->events;
        if ($stored === $value) {
            return null;
        }
        $record->update(['events' => $value]);

        return new Change($stored, $value);
    }

    public function options(?Model $record): Options
    {
        $options = array_map(fn (string $name): Option => Option::make($name, $this->plugin->labelOf($name) ?? $name)->description($name), array_keys($this->plugin->events));
        // An event that the application no longer declares stays listed while the webhook holds it.
        foreach ($record === null ? [] : $record->events as $name) {
            if (! isset($this->plugin->events[$name])) {
                $options[] = Option::make($name, $name);
            }
        }

        return Options::make($options);
    }
}
