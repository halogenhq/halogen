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
     * What the page holds, or a refusal of a save whose version another save overtook.
     *
     * @template TInput of Input
     *
     * @param  FormPage<TInput>  $page
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  mixed  $sent  The version that the save carries.
     * @return TInput|null
     *
     * @throws StaleRecord
     */
    public function current(FormPage $page, array $fields, mixed $sent): ?Input
    {
        $isCompared = is_string($sent) && $sent !== '';
        // Before the data, so that a save between the two is a conflict rather than lost.
        $current = $isCompared && ! $page instanceof OfRecord ? $page->version() : null;
        $mounted = $page->mount();
        if ($isCompared && $page instanceof OfRecord) {
            $current = self::versionOf($mounted);
        }
        if ($isCompared && $current !== null && ! hash_equals($current, $sent)) {
            throw new StaleRecord(new Conflict(new Map($mounted === null ? [] : $this->shown($fields, $mounted)), $current));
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
