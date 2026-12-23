<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\Tenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * The names of a panel's channels, under a tenant where it has them, without the prefix that a private one has on the wire.
 *
 * @internal
 */
final readonly class Channels
{
    public const string TENANT = '{tenant}';

    // What the server takes, less the longest prefix.
    private const int LENGTH = 200 - 9;

    private function __construct(private string $panel, private ?string $tenant) {}

    /** Null where no channel can have the tenant's key in its name. */
    public static function of(PanelDefinition $panel, (Model&Tenant)|null $tenant): ?self
    {
        return self::under($panel->path, $tenant === null ? null : (string) RecordKey::of($tenant->getRouteKey()));
    }

    public static function under(string $path, ?string $tenant): ?self
    {
        $path = self::segment($path);

        return ($path === '' || self::isName($path)) && ($tenant === null || self::isSegment($tenant))
            ? new self(($path === '' ? 'root' : $path).($tenant === null ? '' : ".{$tenant}"), $tenant)
            : null;
    }

    /** What an event tells of a resource's records on. Null where it is under a record whose key no channel can name. */
    public function resource(string $slug): ?string
    {
        $slug = self::segment($slug);
        $name = "halogen.{$this->panel}.{$slug}";

        return self::isSegment($slug) && self::isName($name) ? $name : null;
    }

    /** The slug of the resource that a channel is about, as far as its name tells. */
    public function slugOf(string $name): ?string
    {
        $start = "halogen.{$this->panel}.";

        return str_starts_with($name, $start) ? str_replace(';', '/', explode('.', substr($name, strlen($start)), 2)[0]) : null;
    }

    /** Null for a key that no channel can name, whose list alone hears of it. */
    public function record(string $slug, int|string $key): ?string
    {
        $resource = $this->resource($slug);
        $name = "{$resource}.{$key}";

        return $resource !== null && self::isSegment((string) $key) && self::isName($name) ? $name : null;
    }

    /** Null for a document that no channel can name, whose editors hear of it as they next sync. */
    public function document(string $slug, int|string $key, string $field): ?string
    {
        $record = $this->record($slug, $key);
        $name = 'halogen-collaboration.'.substr((string) $record, strlen('halogen.')).".{$field}";

        return $record !== null && self::isSegment($field) && self::isName($name) ? $name : null;
    }

    /** @return array{string, string, string}|null The slug, the record's key and the field of the document that a channel is about, as far as its name tells. */
    public function documentOf(string $name): ?array
    {
        $start = "halogen-collaboration.{$this->panel}.";
        $parts = str_starts_with($name, $start) ? explode('.', substr($name, strlen($start))) : [];

        return count($parts) === 3 ? [str_replace(';', '/', $parts[0]), $parts[1], $parts[2]] : null;
    }

    public function navigation(): string
    {
        return "halogen-navigation.{$this->panel}";
    }

    /** One of the application's own, which `liveOnChannel()` names. */
    public function host(string $channel): string
    {
        return str_replace(self::TENANT, $this->tenant ?? '', $channel);
    }

    /** Null for a key that no channel can name. The name tells the users of two panels apart where their models differ. */
    public static function user(Panels $panels, Authenticatable $user): ?string
    {
        $key = $user->getAuthIdentifier();
        $types = array_values(array_unique(array_map(fn (PanelDefinition $panel): string => self::userType($panel), $panels->all())));
        $own = array_find($types, fn (string $type): bool => $user instanceof $type) ?? $user::class;
        $others = array_filter($types, fn (string $type): bool => $type !== $own);
        $name = 'halogen-user.'.($others === [] ? '' : self::typeName($own, $others).'.').(is_scalar($key) ? $key : '');

        return is_scalar($key) && self::isSegment((string) $key) && self::isName($name) ? $name : null;
    }

    /** What keeps `liveOnChannel()` from the channel, or null. */
    public static function problem(string $channel, bool $hasTenants): ?string
    {
        if (str_starts_with($channel, 'halogen.') || str_starts_with($channel, 'halogen-')) {
            return "[{$channel}] is a name of the panel's own channels. Give the event one outside `halogen.` and `halogen-`.";
        }
        $segments = explode('.', $channel);
        $tenants = count(array_keys($segments, self::TENANT, true));

        return match (true) {
            array_any($segments, fn (string $segment): bool => $segment !== self::TENANT && ! self::isSegment($segment)) => "[{$channel}] isn't a channel's name: join fixed segments of ASCII letters, digits and `_ - = @ , ;`, and `{tenant}`, with dots.",
            $tenants > 1 => "[{$channel}] holds `{tenant}` twice. Keep one.",
            $hasTenants && $tenants === 0 => "[{$channel}] is one that every tenant's lists would share: add the tenant, as in `{$channel}.{tenant}`.",
            ! $hasTenants && $tenants === 1 => "[{$channel}] holds `{tenant}`, and the panel has none. Drop it.",
            default => null,
        };
    }

    private static function userType(PanelDefinition $panel): string
    {
        $provider = config()->string("auth.guards.{$panel->guard}.provider");
        $model = config("auth.providers.{$provider}.model");

        return is_string($model) ? $model : $provider;
    }

    /** @param array<string> $others */
    private static function typeName(string $type, array $others): string
    {
        $name = Str::kebab(class_basename($type));
        $hash = substr(hash('sha256', $type), 0, 16);
        if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $name) !== 1 || strlen($name) > 64) {
            return $hash;
        }

        return array_any($others, fn (string $other): bool => Str::kebab(class_basename($other)) === $name) ? "{$name}-{$hash}" : $name;
    }

    // A dot separates the segments of a name.
    private static function segment(string $text): string
    {
        return str_replace('/', ';', trim($text, '/'));
    }

    private static function isSegment(string $text): bool
    {
        return ! str_contains($text, '.') && self::isName($text);
    }

    private static function isName(string $text): bool
    {
        return strlen($text) <= self::LENGTH && preg_match('/^[-a-zA-Z0-9_=@,.;]+$/D', $text) === 1;
    }
}
