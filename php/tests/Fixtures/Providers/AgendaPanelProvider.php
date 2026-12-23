<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Providers;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Agenda\TalkResource;
use Halogen\Tests\Fixtures\Agenda\WorkshopResource;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Http\Request;

/** A panel whose members each have a language and a time zone. */
final class AgendaPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        $user = fn (Request $request): ?User => $request->user() instanceof User ? $request->user() : null;
        $own = fn (Request $request, string $name): ?string => is_string($value = $user($request)?->getAttribute($name)) ? $value : null;

        return Panel::make('agenda')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([TalkResource::class, WorkshopResource::class])
            ->localeUsing(fn (Request $request): ?string => $own($request, 'locale') ?? $request->getPreferredLanguage(['en', 'vi']))
            ->translations('vi', dirname(__DIR__).'/Agenda/lang/vi.json')
            ->timezone('Asia/Ho_Chi_Minh')
            ->timezoneUsing(fn (Request $request): ?string => $own($request, 'timezone'));
    }
}
