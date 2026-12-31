<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Ai\AiAccess;
use Halogen\Ai\IdentityProvider;
use Halogen\Ai\OAuthServer;
use Halogen\Ai\ProgramProblems;
use Halogen\Api\Api;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Http\ResourceActions;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\SeriesTags;
use Halogen\Tests\Fixtures\Studio\PurgeCache;
use Halogen\Tests\Fixtures\Vault\LearnRiddle;
use Halogen\Tests\Fixtures\Vault\ProfilePage;
use Halogen\Tests\Fixtures\Vault\Riddle;
use Halogen\Tests\WireTestCase;

uses(WireTestCase::class);

/** @return list<string> */
function programProblems(Panel $panel): array
{
    $definition = $panel->definition();

    return ProgramProblems::of($definition, PanelResources::build($definition, app()), app(RelationManagers::class), app(ResourceActions::class));
}

it('asks for the tokens that an API reads', function () {
    expect(programProblems(Panel::make('one')->accessFor('open-admin')->withoutUi()->api(Api::make())))->toBe(['api() has nothing to sign in with: add `accessTokens()` or `oauth()` to the panel.']);
});

it('asks for the tokens that an MCP server reads', function () {
    expect(programProblems(Panel::make('one')->accessFor('open-admin')->withoutUi()->mcp(Mcp::make())))->toBe(['mcp() has nothing to sign in with: add `accessTokens()` or `oauth()` to the panel.']);
});

it('reports what a resource opens and the MCP server can\'t serve', function () {
    $articles = new class extends ArticleResource
    {
        public function slug(): string
        {
            return 'runs';
        }

        public function ai(Columns $article): AiAccess
        {
            return AiAccess::read()->relationManager(SeriesTags::class);
        }
    };
    app()->instance($articles::class, $articles);
    $problems = programProblems(Panel::make('one')->accessFor('open-admin')->withoutUi()->accessTokens()->mcp(Mcp::make()->action(PurgeCache::class))->resources([$articles::class]));

    expect($problems)->toHaveCount(2)
        ->and($problems[0])->toStartWith('mcp(): ')->toContain('PurgeCache is on no page of the panel')
        ->and($problems[1])->toContain('::ai() opens ')->toContain('SeriesTags, which `relationManagers()` doesn\'t list.');
});

it('reports an identity provider without the MCP server that its tokens are for', function () {
    $oauth = OAuthServer::make()->identityProvider(IdentityProvider::make('https://idp.example', 'https://idp.example/keys'));

    expect(programProblems(Panel::make('one')->accessFor('open-admin')->renderer(PlainRenderer::class)->accessTokens()->oauth($oauth)->api(Api::make())))
        ->toBe(['identityProvider() gives tokens of the MCP server alone: add `mcp()` to the panel.'])
        ->and(fn () => IdentityProvider::make('https://idp.example', 'http://idp.example/keys'))->toThrow(InvalidArgumentException::class)
        ->and(fn () => IdentityProvider::make('https://idp.example', 'https://idp.example/keys')->algorithms('HS256'))->toThrow(InvalidArgumentException::class);
});

it('reports what a resource opens and the API can\'t serve', function () {
    $articles = new class extends ArticleResource
    {
        public function slug(): string
        {
            return 'runs';
        }

        public function hasCreatePage(): bool
        {
            return false;
        }

        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->create()->relationManager(SeriesTags::class);
        }
    };
    app()->instance($articles::class, $articles);
    $problems = programProblems(Panel::make('one')->accessFor('open-admin')->withoutUi()->accessTokens()->api(Api::make()->action(PurgeCache::class))->resources([$articles::class]));

    expect($problems)->toHaveCount(4)
        ->and($problems[0])->toContain('PurgeCache is on no page of the panel')
        ->and($problems[1])->toContain('can\'t serve [runs]')
        ->and($problems[2])->toContain('hasCreatePage()')
        ->and($problems[3])->toContain('SeriesTags, which `relationManagers()` doesn\'t list.');
});

/** @extends resource<Course> */
final class SyllabusResource extends Resource
{
    protected string $model = Course::class;

    public function form(Columns $course): Form
    {
        return Form::make([FileUpload::make($course->cover)->disk('local')]);
    }

    public function table(Columns $course): Table
    {
        return Table::make([]);
    }

    public function api(Columns $course): ApiAccess
    {
        return ApiAccess::read();
    }
}

/** @extends resource<Lesson> */
final class FiledLessonResource extends Resource
{
    protected string $model = Lesson::class;

    public function slug(): string
    {
        return 'files';
    }

    public function parentRelationship(Columns $lesson): Relation
    {
        return $lesson->course;
    }

    public function form(Columns $lesson): Form
    {
        return Form::make([]);
    }

    public function table(Columns $lesson): Table
    {
        return Table::make([]);
    }

    public function api(Columns $lesson): ApiAccess
    {
        return ApiAccess::read();
    }
}

it('reports a nested resource that the files of its parent shadow', function () {
    $problems = programProblems(Panel::make('one')->accessFor('open-admin')->withoutUi()->accessTokens()->api(Api::make())->resources([SyllabusResource::class, FiledLessonResource::class]));

    expect($problems)->toHaveCount(1)->and($problems[0])->toContain("can't serve [files] under [courses], whose records serve their files there");
});

it('refuses what a panel without pages has no use for', function () {
    expect(fn () => Panel::make('one')->accessFor('open-admin')->withoutUi()->accessTokens()->definition())->toThrow(LogicException::class, 'serves no programs');
});

it("opens no action of a second factor's provider to programs", function () {
    $panel = Panel::make('safe')->renderer(PlainRenderer::class)->accessFor('open-vault')->profile(ProfilePage::class)->accessTokens()->mcp(Mcp::make()->action(LearnRiddle::class))
        ->multiFactorAuthentication(MultiFactorAuthentication::make()->provider(Riddle::class));

    expect(programProblems($panel))->toHaveCount(1)->and(programProblems($panel)[0])->toContain('LearnRiddle is on no page of the panel');
});
