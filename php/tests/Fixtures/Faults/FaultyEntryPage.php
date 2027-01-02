<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\Definition;
use Halogen\CustomPage;
use Halogen\HasNavigationBadge;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Tests\Fixtures\Catalog\Certify;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/** A page whose slug the test chooses, with an item and with actions that have none of its values. */
final class FaultyEntryPage extends CustomPage implements HasNavigationBadge
{
    public function __construct(private readonly string $slug = 'entries/{entry}') {}

    public function slug(): string
    {
        return $this->slug;
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function abilityRecord(Request $request): ?Model
    {
        return null;
    }

    public function component(): string
    {
        return 'Entry';
    }

    public function where(): array
    {
        return ['other' => '[0-9]+'];
    }

    public function navigationIcon(): Icon
    {
        return Icon::Globe;
    }

    public function navigationGroup(): string
    {
        return 'Entries';
    }

    public function navigationLabel(): string
    {
        return 'Entry';
    }

    public function navigationBadge(): NavigationBadge
    {
        return new NavigationBadge('1');
    }

    public function headerActions(): array
    {
        return [Certify::using(fn (Definition $action): Definition => $action->name('certify-later')->queued()), Attach::class];
    }
}
