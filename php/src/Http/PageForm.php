<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Form\Field;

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
