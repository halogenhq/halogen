<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\InputClass;
use Halogen\Eloquent\Columns;
use Halogen\Form\RichEditor;
use Halogen\Form\ShownForm;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\RecordForm;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\RichEditorBlockForm;
use Halogen\Schema\RichEditorBlockPreview;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

/**
 * What a rich editor asks for as the user writes: the records that they may mention, and the form and the look of a
 * custom block. It takes a block's values and writes nothing.
 *
 * @internal
 */
final readonly class EditorController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceAccess $access,
        private FormChoices $choices,
        private RecordForm $form,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function mentions(Request $request, RelatedRecords $related, string $field): JsonResponse
    {
        $mentioned = $this->editor($request, $field)->mentioned ?? abort(404);

        return response()->json($related->options($mentioned, Str::trim(ListQuery::text($request->query('search')) ?? '')));
    }

    public function form(Request $request, string $field, string $block): JsonResponse
    {
        $class = $this->block($request, $field, $block);
        $form = $class::form(new Columns($class));
        $schema = $form->toSchema(new ShownForm($form->fields, fn (): bool => true));

        return response()->json(new RichEditorBlockForm($schema, $class::label(), IconDrawings::in($schema) ?? Absent::Property));
    }

    public function preview(Request $request, string $field, string $block): JsonResponse
    {
        $class = $this->block($request, $field, $block);
        $values = $this->form->input($this->resource, $class::form(new Columns($class))->fields, $request->request->all());

        return $this->answer(InputClass::make($class, $values));
    }

    /** The form's rules don't run: a block that the content holds keeps its look once its meetup has started. */
    public function storedPreview(Request $request, string $field, string $block): JsonResponse
    {
        return $this->answer(InputClass::decode($this->block($request, $field, $block), $request->request->all()) ?? abort(422));
    }

    private function answer(CustomBlock $block): JsonResponse
    {
        return response()->json(new RichEditorBlockPreview(new Map($block->config()), (string) $block->preview()->toHtml()));
    }

    /** @return class-string<CustomBlock> */
    private function block(Request $request, string $field, string $id): string
    {
        return $this->editor($request, $field)->contentRules()->blocks[$id] ?? abort(404);
    }

    /**
     * An editor that the user may write in, on some record's page at least.
     *
     * @throws AuthorizationException
     */
    private function editor(Request $request, string $field): RichEditor
    {
        $editor = $this->choices->field($this->resource, $field, FormChoices::operation($this->resource, $request));
        if (! $this->access->allows($this->resource, 'viewAny') && ! $this->access->allows($this->resource, 'create')) {
            throw new AuthorizationException;
        }

        return $editor instanceof RichEditor ? $editor : abort(404);
    }
}
