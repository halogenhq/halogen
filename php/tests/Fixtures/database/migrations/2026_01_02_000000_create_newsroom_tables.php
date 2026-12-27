<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('publications', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->string('slug')->unique();
            $table->timestamps();
        });
        Schema::create('publication_user', function (Blueprint $table) {
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('user_id')->constrained();
        });
        Schema::create('issues', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->string('title');
            $table->string('note')->nullable();
            $table->unsignedInteger('revision')->default(0);
            $table->timestamps();
        });
        Schema::create('articles', function (Blueprint $table) {
            $table->id();
            $table->foreignId('issue_id')->constrained();
            $table->foreignId('author_id')->constrained('users');
            $table->string('title');
            $table->string('section')->default('news');
            $table->string('status')->default('draft');
            $table->unsignedInteger('position')->default(0);
            $table->boolean('featured')->default(false);
            $table->timestamp('printed_at')->nullable();
            $table->timestamps();
        });
        Schema::create('tags', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('parent_id')->nullable()->constrained('tags');
            $table->string('name');
            $table->boolean('featured')->default(false);
            $table->timestamps();
        });
        Schema::create('venues', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->timestamps();
            $table->softDeletes();
        });
        Schema::create('series', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('issue_id')->nullable()->constrained();
            $table->foreignId('parent_id')->nullable()->constrained('series');
            $table->nullableMorphs('lead');
            $table->string('title');
            $table->unsignedInteger('position')->default(0);
            $table->string('desk')->default('news');
            $table->string('beat')->nullable();
            $table->string('city')->nullable();
            $table->string('icon')->nullable();
            $table->timestamps();
        });
        Schema::create('series_tag', function (Blueprint $table) {
            $table->foreignId('series_id')->constrained();
            $table->foreignId('tag_id')->constrained();
            $table->string('source')->default('import');
        });
        Schema::create('series_user', function (Blueprint $table) {
            $table->foreignId('series_id')->constrained();
            $table->foreignId('user_id')->constrained();
        });
        Schema::create('publication_venue', function (Blueprint $table) {
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('venue_id')->constrained();
        });
    }

    public function down(): void
    {
        array_map(Schema::dropIfExists(...), ['publication_venue', 'series_user', 'series_tag', 'series', 'venues', 'tags', 'articles', 'issues', 'publication_user', 'publications']);
    }
};
