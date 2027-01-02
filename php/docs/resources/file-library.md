# File Library

Keep pictures and files in folders, and let many records use the same one.

## Introduction

A [file upload](../forms/file-upload.md) belongs to one record. If twenty campaigns open with the same picture, your team uploads it twenty times and replaces it twenty times.

You may build a library instead. Each picture is a record of its own with a title and a folder, and a campaign points to it. When someone replaces the picture in the library, every campaign shows the replacement.

This page builds a library of pictures in folders, and a form that chooses from it. It uses the fields and columns that you already know, so you may change any part of it. For documents, leave out the `image` rule of the upload.

:::note
If each record should have a copy of its own, you don't need a library. The [Media Library plugin](https://halogenhq.dev/plugins/media-library) has a field that copies a file from another record.
:::

## Creating the models

You need a model for the pictures and one for the folders. A folder may be inside another folder, so it has a relationship to its own model. Here a campaign uses a picture:

```php title="app/Models/Folder.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** A folder of the library, on its own or in another one. */
final class Folder extends Model
{
    /** @return BelongsTo<self, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(self::class);
    }
}
```

```php title="app/Models/Asset.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * A picture that many records may use.
 *
 * @property string $file The path of the picture on the `public` disk.
 */
final class Asset extends Model
{
    /** @return BelongsTo<Folder, $this> */
    public function folder(): BelongsTo
    {
        return $this->belongsTo(Folder::class);
    }
}
```

```php title="app/Models/Campaign.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** An email campaign, which opens with a picture of the library. */
final class Campaign extends Model
{
    /** @return BelongsTo<Asset, $this> */
    public function picture(): BelongsTo
    {
        return $this->belongsTo(Asset::class);
    }
}
```

Create the tables in a migration:

```php title="database/migrations/2026_12_27_000001_create_library_tables.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('folders', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->foreignId('parent_id')->nullable()->constrained('folders');
            $table->timestamps();
        });
        Schema::create('assets', function (Blueprint $table): void {
            $table->id();
            $table->string('title');
            $table->string('file');
            $table->foreignId('folder_id')->nullable()->constrained();
            $table->timestamps();
        });
        Schema::create('campaigns', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->foreignId('picture_id')->constrained('assets');
            $table->timestamps();
        });
    }
};
```

The foreign keys protect your files. The database refuses to delete a picture that a campaign uses, or a folder that still holds a picture or another folder. Your team then sees "Other records use it. Change those first."

## Adding the library

The resource of the pictures has a file upload, and a [tree select](../forms/relationship-select.md#tree-selects) for the folder. The list shows each picture, with a filter by folder:

```php title="app/Admin/AssetResource.php"
use App\Models\Asset;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\ImageColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Asset> */
final class AssetResource extends Resource
{
    public function navigationLabel(): string
    {
        return 'Library';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Images;
    }

    public function recordTitle(Columns $asset): Column
    {
        return $asset->title;
    }

    public function form(Columns $asset): Form
    {
        return Form::make([
            TextInput::make($asset->title)->required()->maxLength(255),
            FileUpload::make($asset->file)->image()->disk('public')->directory('library')->required(),
            TreeSelect::relationship($asset->folder->name, $asset->folder->parent_id)->label('Folder')->nullable(),
        ]);
    }

    public function table(Columns $asset): Table
    {
        return Table::make([
            ImageColumn::make($asset->file)->label('Picture')->decorative()->disk('public'),
            TextColumn::make($asset->title)->searchable()->sortable(),
            TextColumn::relationship($asset->folder->name)->label('Folder')->placeholder('No folder'),
        ])->filters([SelectFilter::relationship($asset->folder->name)->label('Folder')]);
    }
}
```

The upload and the column name the same disk. Files on the `public` disk have public URLs, so anyone with the URL can open them.

The resource of the folders only has a name and a parent, so its form opens over the list:

```php title="app/Admin/FolderResource.php"
use App\Models\Folder;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Folder> */
final class FolderResource extends Resource
{
    public function isSimple(): bool
    {
        return true;
    }

    public function navigationIcon(): Icon
    {
        return Icon::FolderTree;
    }

    public function recordTitle(Columns $folder): Column
    {
        return $folder->name;
    }

    public function form(Columns $folder): Form
    {
        return Form::make([
            TextInput::make($folder->name)->required()->maxLength(255),
            TreeSelect::relationship($folder->parent->name, $folder->parent->parent_id)->label('Inside')->nullable()->ignoreRecord(),
        ]);
    }

    public function table(Columns $folder): Table
    {
        return Table::make([
            TextColumn::make($folder->name)->searchable()->sortable(),
            TextColumn::relationship($folder->parent->name)->label('Inside')->placeholder('Top level'),
        ]);
    }
}
```

`ignoreRecord` leaves the folder itself out of the tree, so that nobody puts a folder inside itself.

## Adding several pictures at once

After a photo shoot, your team may have twenty pictures to add. A [resource action](../actions/index.md#running-an-action-without-a-record) takes them all in one upload, and creates a record for each:

```php title="app/Admin/Actions/UploadPicturesInput.php"
use Halogen\Action\Input;

final readonly class UploadPicturesInput implements Input
{
    /**
     * @param  list<string>  $pictures
     * @param  array<string, string>  $names  The name that each file had on the user's computer, by its path.
     */
    public function __construct(public array $pictures, public array $names = []) {}
}
```

```php title="app/Admin/Actions/UploadPictures.php"
use App\Models\Asset;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;

/** @extends ResourceAction<Asset, UploadPicturesInput> */
final class UploadPictures extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(UploadPicturesInput::class, fn (Columns $input): array => [
            FileUpload::make($input->pictures)
                ->image()
                ->disk('public')
                ->directory('library')
                ->required()
                ->maxFiles(20)
                ->storeFileNamesIn($input->names),
            Hidden::make($input->names),
        ]);
    }

    public function handle(UploadPicturesInput $input): ActionResult
    {
        foreach ($input->pictures as $file) {
            $asset = new Asset;
            $asset->title = pathinfo($input->names[$file], PATHINFO_FILENAME);
            $asset->file = $file;
            $asset->save();
        }

        return ActionResult::success('Added '.count($input->pictures).' pictures.');
    }
}
```

Each picture needs a title. `storeFileNamesIn` keeps the name that each file had on the user's computer, so `Summer sale.png` becomes "Summer sale". The hidden field holds the names.

Add the action to the header of the list:

```php title="app/Admin/AssetResource.php"
use App\Admin\Actions\UploadPictures;

public function indexHeaderActions(): array
{
    return [UploadPictures::class];
}
```

The button only appears for someone who may create a picture. The action asks the `create` ability of the policy below.

## Deciding who can change a file

A change in the library reaches every record that uses the file. You may let the whole team add pictures, and only admins replace or delete them:

```php title="app/Policies/AssetPolicy.php"
use App\Models\Asset;
use App\Models\User;

final class AssetPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Asset $asset): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Asset $asset): bool
    {
        return $user->isAdmin();
    }
}
```

Write a policy for the folders in the same way. Then register both resources in the panel.

If your panel has [tenants](../users/tenancy.md), give the pictures and the folders a tenant too. Each tenant then has a library of its own.

## Choosing a file

In the form of the campaign, choose the picture with a relationship select:

```php title="app/Admin/CampaignResource.php"
use App\Models\Asset;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

public function form(Columns $campaign): Form
{
    return Form::make([
        TextInput::make($campaign->name)->required()->maxLength(255),
        Select::relationship($campaign->picture->title)
            ->label('Picture')
            ->required()
            ->searchable()
            ->optionImageUsing(fn (Asset $asset): string => "/storage/{$asset->file}")
            ->tableSelect()
            ->createOptionForm(),
    ]);
}
```

Your team has three ways to fill it:

- Type a title in the list. `optionImageUsing` shows the picture before each title.
- Open the library in a window with `tableSelect`, and use its search and its folder filter.
- Upload a picture with `createOptionForm`. A window opens with the form of the library, and the select chooses the picture after the save.

The window and the form follow the library's policy. Someone who may not add pictures doesn't see the option to create one.

To check your library, create a campaign and upload a picture from its form. Open the library, and delete the picture. The delete is refused, because the campaign uses it.
