<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('courses', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->string('title');
            $table->string('stage')->default('draft');
            $table->string('cover')->nullable();
            $table->string('invite_code')->nullable();
            $table->boolean('secret')->default(false);
            $table->unsignedInteger('position')->default(0);
            $table->unsignedInteger('revision')->default(0);
            $table->timestamps();
            $table->softDeletes();
        });
        Schema::create('lessons', function (Blueprint $table) {
            $table->id();
            $table->foreignId('course_id')->constrained();
            $table->foreignId('companion_id')->nullable()->constrained('courses');
            $table->string('slug');
            $table->string('title');
            $table->string('handout')->nullable();
            $table->boolean('done')->default(false);
            $table->unsignedInteger('position')->default(0);
            $table->timestamps();
            $table->unique(['course_id', 'slug']);
        });
        Schema::create('recordings', function (Blueprint $table) {
            $table->id();
            $table->foreignId('lesson_id')->constrained();
            $table->timestamps();
        });
        Schema::create('exercises', function (Blueprint $table) {
            $table->id();
            $table->foreignId('course_id')->constrained();
            $table->string('title');
            $table->timestamps();
            $table->softDeletes();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('exercises');
        Schema::dropIfExists('recordings');
        Schema::dropIfExists('lessons');
        Schema::dropIfExists('courses');
    }
};
