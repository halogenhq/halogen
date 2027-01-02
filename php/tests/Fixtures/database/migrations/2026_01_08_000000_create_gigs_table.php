<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halls', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->string('email')->unique();
            $table->string('plan')->nullable();
            $table->string('door_code')->nullable();
            $table->boolean('is_guarded')->default(false);
            $table->foreignId('band_id')->nullable()->constrained();
            $table->timestamps();
            $table->softDeletes();
        });
        Schema::create('gigs', function (Blueprint $table) {
            $table->id();
            $table->string('title');
            $table->foreignId('hall_id')->constrained();
            $table->foreignId('promoter_id')->nullable()->constrained('bands');
            $table->timestamps();
        });
        Schema::create('riders', function (Blueprint $table) {
            $table->id();
            $table->foreignId('gig_id')->constrained();
            $table->string('contact');
            $table->json('needs')->default(new Expression("('[]')"));
            $table->boolean('signed')->default(false);
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('riders');
        Schema::dropIfExists('gigs');
        Schema::dropIfExists('halls');
    }
};
