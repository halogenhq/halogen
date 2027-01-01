<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\FormPage;
use Halogen\PanelResources;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use LogicException;

/**
 * A page's form that the user may save, and what it takes. It stops a live validation as `RecordSave` does.
 *
 * @internal
 */
final class PageSave implements ValidatesWhenResolved
{
    public readonly PageResource $resource;

    /** @var FormPage<*> */
    public readonly FormPage $page;

    /** @var array<string, mixed> */
    private array $values = [];

    /** The one that the save goes over, or null for any. */
    public private(set) ?string $version = null;

    private ?StaleRecord $overtaken = null;

    public function __construct(
        PanelResources $resources,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly PageForm $data,
        private readonly Request $request,
        #[RouteParameter('resource')] string $resource,
    ) {
        $found = $resources->get($resource);
        if (! $found instanceof PageResource || ! $found->page instanceof FormPage) {
            throw new LogicException("{$resource} is no page that saves a form.");
        }
        [$this->resource, $this->page] = [$found, $found->page];
    }

    public function validateResolved(): void
    {
        $this->access->authorize($this->resource, 'update');
        $fields = $this->form->fields($this->resource, null);
        $mounted = $this->page->mount();
        $stored = $mounted === null ? null : $this->data->stored($fields, $mounted);
        $sent = $this->request->request->all();
        if ($this->request->isAttemptingPrecognition()) {
            $this->form->check($this->request, $this->resource, $fields, $sent, $this->resource->resolveForm()->layouts(), stored: $stored);

            return;
        }
        $this->version = $mounted === null ? null : PageForm::seen($this->resource, $this->page, $this->request->headers->get('If-Match'));
        try {
            $this->values = $this->form->input($this->resource, $fields, $sent, $stored);
        } catch (ValidationException $invalid) {
            try {
                $this->data->current($this->page, PageForm::key($this->resource), $fields, $this->version);
            } catch (StaleRecord $stale) {
                $this->overtaken = $stale;

                return;
            }
            throw $invalid;
        }
    }

    /**
     * @return array<string, mixed>
     *
     * @throws StaleRecord Where another save overtook this one, whose errors wait for its merge.
     */
    public function values(): array
    {
        return $this->overtaken === null ? $this->values : throw $this->overtaken;
    }
}
