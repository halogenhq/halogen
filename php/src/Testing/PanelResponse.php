<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\Status;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use Symfony\Component\HttpFoundation\Response;

/**
 * What the panel answers a write with, which leads back to a page. `assertInvalid()` and `assertValid()` read its errors.
 *
 * @extends TestResponse<Response>
 */
final class PanelResponse extends TestResponse
{
    /**
     * @internal
     *
     * @param  TestResponse<Response>  $response
     */
    public static function of(TestResponse $response): self
    {
        $answer = new self($response->baseResponse, $response->baseRequest);
        $answer->exceptions = $response->exceptions;

        return $answer;
    }

    /** The page that the write leads to holds a toast of the status, with the title where the test gives one. */
    public function assertNotified(Status $status, ?string $title = null): self
    {
        Toasts::assertHas($this->flashed(), $status, $title);

        return $this;
    }

    public function assertNotNotified(): self
    {
        Toasts::assertNone($this->flashed());

        return $this;
    }

    /** The write went through: it left no error, and no toast of a danger. */
    public function assertSaved(): self
    {
        $toasts = Arr::wrap($this->flashed()['toasts'] ?? []);
        $refusals = array_filter($toasts, fn (mixed $toast): bool => is_array($toast) && ($toast['status'] ?? null) === Status::Danger->value);
        Assert::assertSame([], array_column($refusals, 'title'), 'The panel refused the write.');
        $this->assertValid();
        Assert::assertTrue($this->isRedirect() || $this->isSuccessful(), "The write got the status {$this->getStatusCode()}.");

        return $this;
    }

    /** @return array<mixed> */
    private function flashed(): array
    {
        return Arr::wrap(Session::get('inertia.flash_data'));
    }
}
