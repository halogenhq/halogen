<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Form\Field;
use Halogen\FormPage;
use Halogen\Http\Pages\OfRecord;
use Halogen\Schema\Conflict;
use Halogen\Schema\Map;

/**
 * What a page's data gives its form.
 *
 * @internal
 */
final readonly class PageForm
{
    public function __construct(private RecordValues $values) {}

    /**
     * @param  list<Field>  $fields  Those that the user sees.
     * @return array<string, mixed>
     */
    public function stored(array $fields, Input $data): array
    {
        return $this->values->hydrate(new NoRecord, $fields, InputClass::values($data));
    }

    /**
     * The version that a save goes over, as its request names it. Null for any, and for a page whose last save wins.
     *
     * @param  FormPage<*>  $page
     */
    public static function seen(PageResource $resource, FormPage $page, ?string $sent): ?string
    {
        if (! self::isChecked($resource) || $sent === null && ! $page instanceof OfRecord && $page->version() === null) {
            return null;
        }

        return RecordVersion::named($sent, self::key($resource));
    }

    /** Whether the page compares versions: that of a record does where the record's resource does. */
    public static function isChecked(PageResource $resource): bool
    {
        return $resource->parentResource()?->hasVersionCheck() ?? true;
    }

    /** What the page's version goes with: the route key of its record, or its own slug. */
    public static function key(PageResource $resource): string
    {
        $record = $resource->parentRecord();

        return $record === null ? $resource->path() : RecordVersion::key($record);
    }

    /**
     * What the page holds, or a refusal of a save whose version another save overtook.
     *
     * @template TInput of Input
     *
     * @param  FormPage<TInput>  $page
     * @param  string  $key  What its version goes with.
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  string|null  $seen  The version that the save goes over, or null for any.
     * @return TInput|null
     *
     * @throws StaleRecord
     */
    public function current(FormPage $page, string $key, array $fields, ?string $seen): ?Input
    {
        // Before the data, so that a save between the two is a conflict rather than lost.
        $current = $seen === null || $page instanceof OfRecord ? null : $page->version();
        $mounted = $page->mount();
        if ($seen !== null && $page instanceof OfRecord) {
            $current = self::versionOf($mounted);
        }
        if ($seen !== null && $current !== null && ! hash_equals($current, $seen)) {
            throw new StaleRecord(new Conflict(new Map($mounted === null ? [] : $this->shown($fields, $mounted)), EntityTag::of($key, $current)));
        }

        return $mounted;
    }

    /** The version of a record's page, which its data gives. */
    public static function versionOf(?Input $mounted): string
    {
        return substr(hash_hmac('sha256', serialize($mounted === null ? [] : InputClass::values($mounted)), config()->string('app.key')), 0, 16);
    }

    /**
     * As the browser holds them.
     *
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public function shown(array $fields, Input $data): array
    {
        return $this->values->encode($fields, $this->stored($fields, $data));
    }
}
