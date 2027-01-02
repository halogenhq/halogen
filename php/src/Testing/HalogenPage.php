<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\UrlAction;
use Halogen\Notification;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\Operation;
use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Illuminate\Support\Arr;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use stdClass;
use Symfony\Component\HttpFoundation\Response;
use Throwable;

/** A page of the panel, as a test reads it. */
final readonly class HalogenPage
{
    use AssertsCustomProps;
    use AssertsForm;
    use AssertsPageActions;
    use AssertsTable;
    use AssertsWidgets;

    /**
     * @param  list<string>  $onceProps
     * @param  list<string>  $sharedProps
     */
    private function __construct(
        public string $component,
        public string $version,
        public stdClass $props,
        public stdClass $flash,
        public array $onceProps,
        public array $sharedProps,
        public string $url,
        public int $status,
        private ?Throwable $exception = null,
    ) {}

    /**
     * Fails unless the response is a page of a panel. With `opis/json-schema` installed, the page must hold to Halogen's contract too.
     *
     * @param  TestResponse<Response>  $response
     */
    public static function from(TestResponse $response): self
    {
        $page = self::read((string) $response->getContent(), $response->getStatusCode(), FailureCause::in($response));
        Assert::assertNotNull($page, 'The response is no page of a Halogen panel: it has the status '.self::answered($response).'.'.FailureCause::of($response));
        if (ContractValidator::isInstalled()) {
            Assert::assertSame([], ContractValidator::page($page, $response->baseRequest?->hasHeader('X-Inertia-Partial-Component') ?? false), "The page {$page->component} breaks the contract.");
        }

        return $page;
    }

    /** @internal */
    public static function read(string $body, int $status = 200, ?Throwable $exception = null): ?self
    {
        if (preg_match('/<script data-page="app" type="application\/json">(.*?)<\/script>/s', $body, $found) === 1) {
            $body = $found[1];
        }
        $page = json_decode($body);
        if (! $page instanceof stdClass || ! is_string($page->component ?? null)) {
            return null;
        }

        return new self(
            $page->component,
            is_string($page->version ?? null) ? $page->version : '',
            ($page->props ?? null) instanceof stdClass ? $page->props : new stdClass,
            ($page->flash ?? null) instanceof stdClass ? $page->flash : new stdClass,
            array_map(strval(...), array_keys((array) ($page->onceProps ?? []))),
            array_values(array_filter((array) ($page->sharedProps ?? []), is_string(...))),
            is_string($page->url ?? null) ? $page->url : '',
            $status,
            $exception,
        );
    }

    /**
     * With the props that a reload of some answers.
     *
     * @internal
     */
    public function with(self $reload): self
    {
        return new self($this->component, $this->version, (object) [...(array) $this->props, ...(array) $reload->props], $this->flash, $this->onceProps, $this->sharedProps, $this->url, $this->status, $reload->exception);
    }

    /** @param TestResponse<Response> $response */
    private static function answered(TestResponse $response): string
    {
        $status = $response->getStatusCode();
        $to = $response->headers->get('Location');

        return match (true) {
            $to !== null => "{$status} and leads to {$to}",
            default => (string) $status,
        };
    }

    /** A prop by its path, such as `records.total`, with objects as arrays. */
    public function prop(string $path): mixed
    {
        return Arr::get($this->arrayOf($this->props), $path);
    }

    public function assertComponent(PageComponent $component): self
    {
        Assert::assertSame($component->value, $this->component, "{$this->describe()} is another page.");

        return $this;
    }

    public function assertProp(string $path, mixed $expected): self
    {
        Assert::assertTrue(Arr::has($this->arrayOf($this->props), $path), "The page has no prop [{$path}].");
        Assert::assertEquals($expected, $this->prop($path), "The prop [{$path}] is another.");

        return $this;
    }

    public function assertMissingProp(string $path): self
    {
        Assert::assertFalse(Arr::has($this->arrayOf($this->props), $path), "The page has the prop [{$path}].");

        return $this;
    }

    /**
     * The words of an action's button, in a row, above the rows or in the header.
     *
     * @param  UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     */
    public function assertActionHasLabel(UrlAction|string $action, string $label): self
    {
        return $this->assertShown($action, 'label', $label);
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertActionHasColor(UrlAction|string $action, Color|CustomColor $color): self
    {
        return $this->assertShown($action, 'color', json_decode((string) json_encode($color), associative: true));
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    private function assertShown(UrlAction|string $action, string $part, mixed $expected): self
    {
        $name = WireNames::action($action);
        $places = ['resource.table.recordActions', 'resource.table.toolbarActions', 'resource.table.headerActions', 'headerActions', 'page.headerActions', 'dashboard.headerActions'];
        $shown = array_merge([], ...array_map(fn (string $place): array => self::itemsIn(Arr::wrap($this->prop($place))), $places));
        $found = array_find($shown, fn (array $one): bool => $one['name'] === $name)
            ?? Assert::fail($this->told("should have the action [{$name}] and has {$this->listed(array_column($shown, 'name'))}"));
        Assert::assertSame($expected, $found['item'][$part] ?? null, $this->told("shows another {$part} of the action [{$name}]"));

        return $this;
    }

    /** The error of a field, whose message the page shows under it. */
    public function assertInvalid(string $field, ?string $message = null): self
    {
        $errors = $this->arrayOf($this->props->errors ?? null);
        Assert::assertArrayHasKey($field, $errors, "The page shows no error of [{$field}].");
        if ($message !== null) {
            Assert::assertSame($message, $errors[$field]);
        }

        return $this;
    }

    public function assertForbidden(?string $message = null): self
    {
        return $this->assertRefused(Response::HTTP_FORBIDDEN, $message);
    }

    public function assertNotFound(): self
    {
        return $this->assertRefused(Response::HTTP_NOT_FOUND, null);
    }

    public function assertNotified(Status $status, ?string $title = null): self
    {
        Toasts::assertHas($this->arrayOf($this->flash), $status, $title, $this->cause());

        return $this;
    }

    /** The page shows the whole message: its status, title, text, color, icon and buttons. */
    public function assertNotification(Notification $notification): self
    {
        Toasts::assertHolds($this->arrayOf($this->flash), $notification, $this->cause());

        return $this;
    }

    /** The action stopped with a danger message, which keeps its modal open with what the user entered. */
    public function assertActionHalted(): self
    {
        return $this->assertNotified(Status::Danger);
    }

    public function assertNotNotified(): self
    {
        Toasts::assertNone($this->arrayOf($this->flash));

        return $this;
    }

    /** The table of a relation manager by its relation's name on the wire, which the page holds once its tab is open. */
    public function relationManager(string $relation): RelatedTable
    {
        $table = $this->arrayOf($this->props)["relationManager:{$relation}"] ?? null;
        Assert::assertIsArray($table, "{$this->describe()} holds no table of [{$relation}].");

        return new RelatedTable($relation, $table);
    }

    protected function table(): array
    {
        return $this->arrayOf($this->props);
    }

    /**
     * One of the views that the list's Views menu holds, with the query that it keeps in `state.query`.
     *
     * @return array<mixed>
     */
    public function savedView(string $name): array
    {
        $views = $this->savedViews();

        return array_find($views, fn (array $view): bool => ($view['name'] ?? null) === $name)
            ?? Assert::fail($this->told("has no saved view [{$name}]. It has {$this->listed(array_column($views, 'name'))}"));
    }

    public function assertSavedViewMissing(string $name): self
    {
        Assert::assertNotContains($name, array_column($this->savedViews(), 'name'), $this->told("has the saved view [{$name}]"));

        return $this;
    }

    /** @return list<array<mixed>> */
    public function savedViews(): array
    {
        $menu = $this->table()['savedViews'] ?? Assert::fail($this->told('has no Views menu'));

        /** @var list<array<mixed>> */
        return is_array($menu) ? $menu['views'] ?? [] : [];
    }

    /**
     * What the form sends as the page opens: the values of the record, or the defaults of the fields on a create page. A test
     * changes some and sends the rest, as the browser does.
     *
     * @return array<string, mixed>
     */
    public function submitted(): array
    {
        return $this->form()->input($this->opened());
    }

    /**
     * What the create form sends with the values of the record that the page edits.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    public function copied(): array
    {
        $record = $this->opened() ?? [];

        return new ReadForm($this->components(), Operation::Create->value, $record)->input($record);
    }

    /**
     * @internal
     *
     * @return array<mixed>
     */
    public function components(): array
    {
        return (array) ($this->prop('resource.form.components') ?? $this->prop('page.form.components'));
    }

    protected function form(): ReadForm
    {
        $record = $this->opened();
        $operation = match (true) {
            $this->component === PageComponent::ResourcesView->value => Operation::View,
            $record !== null => Operation::Edit,
            default => Operation::Create,
        };

        return new ReadForm($this->components(), $operation->value, $record);
    }

    /** @return array<mixed>|null */
    private function opened(): ?array
    {
        $record = $this->prop('record') ?? $this->prop('recordModal.record');

        return is_array($record) ? $record : null;
    }

    /** @internal What a failing assertion says of the exception behind the page, or behind a prop that it left out. */
    public function cause(): string
    {
        return FailureCause::told($this->exception);
    }

    /** With what an error page says, and never the props, which may hold what a log shouldn't. */
    protected function describe(): string
    {
        $message = $this->component === PageComponent::Error->value ? $this->prop('error.message') : null;
        if (is_string($message) && $this->status >= 500 && $this->exception !== null) {
            $message = $this->exception::class.": {$this->exception->getMessage()} in {$this->exception->getFile()}:{$this->exception->getLine()}";
        }

        return "The page {$this->component} at {$this->url}".(is_string($message) ? " ({$this->status}: {$message})" : '');
    }

    private function assertRefused(int $status, ?string $message): self
    {
        Assert::assertSame($status, $this->status, "{$this->describe()} has the status {$this->status}.");
        if ($message !== null) {
            Assert::assertSame($message, $this->prop('error.message'));
        }

        return $this;
    }

    /** @return array<mixed> */
    private function arrayOf(mixed $value): array
    {
        $array = json_decode((string) json_encode($value), true);

        return is_array($array) ? $array : [];
    }
}
