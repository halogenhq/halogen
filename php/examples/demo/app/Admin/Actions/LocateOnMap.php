<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Venue;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\RequestException;
use Illuminate\Support\Facades\Http;

/**
 * Puts a venue's pin where OpenStreetMap finds its address. The save writes it.
 *
 * @extends FormAction<Venue>
 */
final class LocateOnMap extends FormAction
{
    // Its usage policy asks each application to name itself and to send few searches:
    // https://operations.osmfoundation.org/policies/nominatim/.
    private const string NOMINATIM = 'https://nominatim.openstreetmap.org/search';

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Locate on map'))->rateLimit(Limit::perMinute(10));
    }

    /** @param Columns<Venue> $columns */
    public function handle(FormState $state, Columns $columns): ?ActionResult
    {
        $street = trim((string) $state->get($columns->address));
        $city = trim((string) $state->get($columns->city));
        abort_if($street === '' || $city === '', 422, __('Enter the address and the city first'));
        try {
            $place = Http::withUserAgent(config()->string('app.name').' ('.config()->string('app.url').')')
                ->acceptJson()
                ->get(self::NOMINATIM, array_filter([
                    'street' => $street,
                    'city' => $city,
                    'postalcode' => $state->get($columns->postal_code),
                    'countrycodes' => strtolower((string) $state->get($columns->country_code)),
                    'format' => 'jsonv2',
                    'limit' => 1,
                ]))
                ->throw()
                ->json('0');
        } catch (ConnectionException|RequestException) {
            abort(503, __("OpenStreetMap can't be reached. Try again in a moment."));
        }
        if (! is_array($place) || ! is_numeric($place['lat'] ?? null) || ! is_numeric($place['lon'] ?? null)) {
            return ActionResult::notify(Notification::make(__("OpenStreetMap doesn't know this address. Place the pin by hand."))->status(Status::Warning));
        }
        $state->set($columns->latitude, (float) $place['lat']);
        $state->set($columns->longitude, (float) $place['lon']);

        return null;
    }
}
