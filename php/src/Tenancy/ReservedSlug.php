<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Closure;
use Halogen\I18n\Words;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Support\Str;

/**
 * Refuses a tenant's slug that one of the panel's own addresses has, such as `login`, which would hide the tenant:
 *
 *     TextInput::make($columns->slug)->required()->rules(['alpha_dash', new ReservedSlug])
 */
final readonly class ReservedSlug implements ValidationRule
{
    /** @param string|null $message In place of the rule's own, in the request's language. */
    public function __construct(private ?string $message = null) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (is_string($value) && self::isReserved($value)) {
            $fail($this->message ?? Words::text('The panel uses this address for a page of its own.'));
        }
    }

    /** Whether the panel of the request answers the slug, in any case, with a page of its own. */
    public static function isReserved(string $slug): bool
    {
        $panel = app()->bound(PanelDefinition::class) ? app(PanelDefinition::class) : null;
        if ($panel === null || $panel->tenancy->routePrefix !== null || $panel->tenancy->domain !== null) {
            // The panel's own pages are elsewhere.
            return false;
        }
        /** @var PanelPage|null $registration */
        $registration = $panel->tenancy->registration === null ? null : app()->make($panel->tenancy->registration);

        return in_array(Str::lower($slug), [...PanelResources::RESERVED, 'new', 'manifest.webmanifest', ...($registration === null ? [] : [$registration->slug()])], true);
    }
}
