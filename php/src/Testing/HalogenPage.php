<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Illuminate\Support\Arr;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use stdClass;
use Symfony\Component\HttpFoundation\Response;

/** A page of the panel, as a test reads it. */
final readonly class HalogenPage
{
    use AssertsCustomProps;

    /** @param list<string> $onceProps */
    private function __construct(
        public string $component,
        public string $version,
        public stdClass $props,
        public stdClass $flash,
        public array $onceProps,
    ) {}

    /**
     * Fails unless the response is a page that holds to Halogen's contract.
     *
     * @param  TestResponse<Response>  $response
     */
    public static function from(TestResponse $response): self
    {
        $page = self::read((string) $response->getContent());
        Assert::assertNotNull($page, 'The response is no page of a Halogen panel.');
        Assert::assertSame([], ContractValidator::page($page, $response->baseRequest?->hasHeader('X-Inertia-Partial-Component') ?? false), "The page {$page->component} breaks the contract.");

        return $page;
    }

    /** @internal */
    public static function read(string $body): ?self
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
        );
    }

    /** A prop by its path, such as `records.total`, with objects as arrays. */
    public function prop(string $path): mixed
    {
        return Arr::get($this->arrayOf($this->props), $path);
    }

    public function assertComponent(PageComponent $component): self
    {
        Assert::assertSame($component->value, $this->component);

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

    public function assertNotified(Status $status, string $title): self
    {
        $toasts = array_map(
            fn (mixed $toast): array => is_array($toast) ? [$toast['status'] ?? null, $toast['title'] ?? null] : [],
            (array) ($this->arrayOf($this->flash)['toasts'] ?? []),
        );
        Assert::assertContains([$status->value, $title], $toasts, 'The page shows other toasts: '.json_encode($toasts));

        return $this;
    }

    /** @return array<mixed> */
    private function arrayOf(mixed $value): array
    {
        $array = json_decode((string) json_encode($value), true);

        return is_array($array) ? $array : [];
    }
}
