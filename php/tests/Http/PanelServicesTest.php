<?php

declare(strict_types=1);

use Halogen\DevMcp\DevelopedPanels;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\FormAccess;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Imports;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\PanelServices;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\NewsroomTestCase;
use Halogen\Transfers\PanelSession;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\Finder\Finder;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

uses(NewsroomTestCase::class);

/**
 * What the object holds of a class, itself and through Halogen's own objects.
 *
 * @template T of object
 *
 * @param  class-string<T>  $class
 * @param  array<int, object>  $seen
 * @return list<T>
 */
function heldOf(string $class, mixed $value, array &$seen = []): array
{
    if (is_array($value)) {
        $held = [];
        foreach ($value as $one) {
            array_push($held, ...heldOf($class, $one, $seen));
        }

        return $held;
    }
    // The application's panels are every panel's.
    if (! is_object($value) || isset($seen[spl_object_id($value)]) || $value instanceof Panels) {
        return [];
    }
    $seen[spl_object_id($value)] = $value;
    if ($value instanceof $class) {
        return [$value];
    }
    $held = [];
    for ($of = new ReflectionObject($value); $of && str_starts_with($of->getName(), 'Halogen\\'); $of = $of->getParentClass()) {
        foreach ($of->getProperties() as $property) {
            if (! $property->isStatic() && ! $property->isVirtual() && $property->isInitialized($value)) {
                array_push($held, ...heldOf($class, $property->getRawValue($value), $seen));
            }
        }
    }

    return $held;
}

it('keeps no service of one panel for another in the same process', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    [$ada, $grace] = [editor($forge), editor($anvil)];
    $grace->update(['role' => 'proofreader']);
    $panels = app(Panels::class);
    $session = app(PanelSession::class);
    $panelsOf = function (): array {
        $held = [];
        foreach (PanelServices::SCOPED as $class) {
            foreach (heldOf(PanelDefinition::class, app($class)) as $panel) {
                $held[$panel->id] = true;
            }
        }

        return array_keys($held);
    };
    $sees = fn (): array => [
        app(PanelResources::class)->get(IssueResource::class)->scopedQuery()->pluck('title')->all(),
        app(ResourceAccess::class)->allows(app(PanelResources::class)->get(IssueResource::class), 'create'),
    ];
    issue($forge, 'Spring');
    issue($anvil, 'Theirs');

    Auth::setUser($ada);
    $session->under($panels->get('newsroom'), $forge, function () use ($session, $panels, $anvil, $ada, $grace, $panelsOf, $sees): void {
        expect($panelsOf())->toBe(['newsroom'])->and($sees())->toBe([['Spring'], true]);
        $session->under($panels->get('press'), $anvil, function () use ($grace, $panelsOf, $sees): void {
            Auth::setUser($grace);
            expect($panelsOf())->toBe(['press'])->and($sees())->toBe([['Theirs'], false]);
        });
        Auth::setUser($ada);
        expect($panelsOf())->toBe(['newsroom'])->and($sees())->toBe([['Spring'], true]);
    });
});

it('serves two panels, tenants and users by turns, each what is theirs', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    [$ada, $grace] = [editor($forge), editor($anvil)];
    $grace->update(['role' => 'proofreader']);
    [$spring, $theirs] = [issue($forge, 'Spring'), issue($anvil, 'Theirs')];
    $titles = fn (string $path): mixed => data_get(wire(propsOf(get($path), 'ResourcesIndexProps')), 'records.data.*.title');

    foreach ([1, 2] as $_) {
        switchTo($ada);
        expect($titles('/newsroom/forge/issues'))->toBe(['Spring']);
        get("/newsroom/forge/issues/{$theirs->id}/edit")->assertNotFound();
        patch("/newsroom/forge/issues/{$spring->id}", ['title' => 'Spring'])->assertRedirect();

        switchTo($grace);
        expect($titles('/press/anvil/issues'))->toBe(['Theirs']);
        get('/press/forge/issues')->assertNotFound();
        patch("/press/anvil/issues/{$theirs->id}", ['title' => 'Mine'])->assertForbidden();
    }
    expect($theirs->refresh()->title)->toBe('Theirs');
});

it('forgets each scoped service that reaches the panel, its resources or its access', function () {
    $scoped = [];
    foreach (Finder::create()->files()->name('*.php')->in(__DIR__.'/../../src') as $file) {
        $class = 'Halogen\\'.strtr($file->getRelativePathname(), ['/' => '\\', '.php' => '']);
        if (str_contains($file->getContents(), "\n#[Scoped]\n") && class_exists($class) && (new ReflectionClass($class))->getAttributes(Scoped::class) !== []) {
            $scoped[] = $class;
        }
    }
    $reaches = function (string $class) use (&$reaches): bool {
        if (in_array($class, [PanelDefinition::class, PanelResources::class, ResourceAccess::class], true)) {
            return true;
        }
        $parameters = class_exists($class) && str_starts_with($class, 'Halogen\\') ? (new ReflectionClass($class))->getConstructor()?->getParameters() ?? [] : [];

        return array_any($parameters, fn (ReflectionParameter $parameter): bool => $parameter->getType() instanceof ReflectionNamedType && $reaches($parameter->getType()->getName()));
    };

    expect($scoped)->toContain(...PanelServices::SCOPED)
        ->and(array_values(array_diff(array_filter($scoped, $reaches), PanelServices::SCOPED)))->toBe([]);
});

it('gives no request the access that the development server describes a resource with', function () {
    $held = fn (): array => heldOf(ResourceAccess::class, app(FormAccess::class));
    app(PanelSession::class)->under(app(Panels::class)->get('newsroom'), null, function () use ($held): void {
        app(DevelopedPanels::class)->describe('newsroom', 'issues');
        expect($held())->toBe([app(ResourceAccess::class)]);
    });
    $proofreader = editor(publication('forge'));
    $proofreader->update(['role' => 'proofreader']);
    expect(fn () => app(DevelopedPanels::class)->pageSchema('newsroom', 'issues', 'create', (string) $proofreader->id))->toThrow("doesn't let the user");
});

/**
 * A resource that counts how often its form is built, and names the tenant in it.
 *
 * @return Halogen\Resource<Issue>&object{built: int}
 */
function countedIssues(): Resource
{
    return new /** @extends Halogen\Resource<Issue> */ class extends Resource
    {
        public int $built = 0;

        protected string $model = Issue::class;

        public function form(Columns $issue): Form
        {
            $this->built++;
            $tenant = app(CurrentTenant::class)->get();
            $name = $tenant instanceof Publication ? $tenant->name : 'Nobody';

            return Form::make([TextInput::make($issue->title)->label($name.' '.app()->getLocale()), TextInput::make($issue->note)->disabled()])->disabledWhen(field($issue->title)->eq('Archived'));
        }

        public function table(Columns $issue): Table
        {
            return Table::make([]);
        }
    };
}

it('builds a form once for one reader, and again for another', function () {
    $issues = countedIssues();
    $label = fn (): string => $issues->resolveForm()->fields[0]->resolvedLabel();
    $tenant = app(CurrentTenant::class);

    expect([$label(), $label()])->toBe(['Nobody en', 'Nobody en'])->and($issues->built)->toBe(1);
    $tenant->set($forge = publication('forge'));
    expect([$label(), $label()])->toBe(['The Forge en', 'The Forge en'])->and($issues->built)->toBe(2);
    app()->setLocale('vi');
    expect($label())->toBe('The Forge vi')->and($issues->built)->toBe(3);
    actingAs(editor($forge));
    $label();
    expect($issues->built)->toBe(4)
        ->and((clone $issues)->resolveForm())->not->toBe($issues->resolveForm());
});

it('locks the fields of one record, and opens those of an import, in no form of the request', function () {
    actingAs(editor($forge = publication('forge')));
    $issues = countedIssues();
    $form = app(PanelSession::class)->under(app(Panels::class)->get('newsroom'), $forge, fn (): RecordForm => app(RecordForm::class));
    $locked = fn (Field ...$fields): array => array_map(fn (Field $field): bool => $field->isLocked, $fields);

    expect($locked(...$form->fields($issues, issue($forge, 'Archived'))))->toBe([true, true])
        ->and($locked(...$form->fields($issues, issue($forge, 'Spring'))))->toBe([false, false])
        ->and($locked(...$issues->resolveForm()->fields))->toBe([false, false])
        ->and($form->fields($issues, null, imported: ['note'])[1]->writesOn(Operation::Create))->toBeTrue()
        ->and($issues->resolveForm()->fields[1]->writesOn(Operation::Create))->toBeFalse();
});

it('imports into a disabled field that only an edit page shows, and leaves it disabled', function () {
    $issues = countedIssues();
    $note = $issues->resolveForm()->fields[1]->visibleOn(Operation::Edit);

    expect(Imports::field($issues, ImportColumn::make((new Columns(Issue::class))->note)))->toBe($note)
        ->and($note->writesOn(Operation::Edit))->toBeFalse();
});
