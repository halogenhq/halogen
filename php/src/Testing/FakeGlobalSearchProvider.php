<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\Schema\GlobalSearchResult;
use Illuminate\Contracts\Auth\Authenticatable;
use PHPUnit\Framework\Assert;

/**
 * Stands in for a search of the host's or of a plugin's: it finds the same results for every search, and remembers what was
 * searched. The container gives it to the panel in the real one's place:
 *
 *     $help = FakeGlobalSearchProvider::make('help', 'Help')->result('Writing a post', '/help/posts');
 *     app()->instance(HelpCenter::class, $help);
 */
final class FakeGlobalSearchProvider implements GlobalSearchProvider
{
    /** @var list<GlobalSearchResult> */
    private array $results = [];

    /** @var list<string> */
    private array $searches = [];

    private function __construct(private readonly string $id, private readonly string $label) {}

    /** @param string $id In kebab case. */
    public static function make(string $id, string $label): self
    {
        return new self($id, $label);
    }

    /** Adds one to what every search finds. */
    public function result(string $title, string $url): self
    {
        $this->results[] = new GlobalSearchResult($title, $url);

        return $this;
    }

    public function id(): string
    {
        return $this->id;
    }

    public function label(): string
    {
        return $this->label;
    }

    public function results(string $search, Authenticatable $user): array
    {
        $this->searches[] = $search;

        return $this->results;
    }

    /** @return list<string> In their order, each as the panel trimmed it. */
    public function searches(): array
    {
        return $this->searches;
    }

    public function assertSearched(string $search): void
    {
        Assert::assertContains($search, $this->searches, "The global search provider [{$this->id}] never searched [{$search}], but ".json_encode($this->searches).'.');
    }

    public function assertNothingSearched(): void
    {
        Assert::assertSame([], $this->searches, "The global search provider [{$this->id}] searched.");
    }
}
