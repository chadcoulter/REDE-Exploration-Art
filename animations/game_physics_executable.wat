(module
  (type $t0 (func (param i32 i32) (result i32)))
  (type $t1 (func (param i32 f64 i32) (result i32)))
  (type $t2 (func (param i32) (result i32)))
  (type $t3 (func (param i32 f64) (result i32)))
  (type $t4 (func (param i64) (result i32)))
  (type $t5 (func (param ) (result i32)))
  (type $t6 (func (param i64 f64) (result i32)))
  (type $t7 (func (param i32 i32 i32) (result i32)))
  (type $t8 (func (param i32 i32) (result f64)))
  (type $t9 (func (param i32) (result f64)))
  (type $CollisionResult (struct
    (field $body_a i32)
    (field $body_b i32)
))
  (type $Contact (struct
    (field $body_a i32)
    (field $body_b i32)
    (field $point i32)
    (field $normal i32)
    (field $penetration f64)
))
  (type $GamePhysicsEngine (struct
    (field $dt f64)
    (field $gravity i32)
    (field $body_count i32)
    (field $field i32)
))
  (type $PhysicsStepResult (struct
    (field $engine i32)
    (field $bodies i32)
))
  (type $RigidBody (struct
    (field $body_type i32)
    (field $position i32)
    (field $velocity i32)
    (field $mass f64)
    (field $inertia f64)
    (field $radius f64)
    (field $restitution f64)
    (field $friction f64)
))
  (type $Vec2 (struct
    (field $x f64)
    (field $y f64)
))
  (import "env" "add_arrays" (func $add_arrays (param i32 i32) (result i32)))
  (import "env" "ai_threat" (func $ai_threat (param i32) (result i32)))
  (import "env" "build_field" (func $build_field (param i32 i32) (result i32)))
  (import "env" "fast_observables" (func $fast_observables (param i32) (result i32)))
  (import "env" "gaussian_kernel" (func $gaussian_kernel (param f64 f64 f64) (result i32)))
  (import "env" "pack_uniform" (func $pack_uniform (param i32) (result i32)))
  (import "env" "qminsky_cinc" (func $qminsky_cinc (param i64 f64)))
  (import "env" "qminsky_init" (func $qminsky_init (param i32 i32) (result i64)))
  (import "env" "qminsky_measure" (func $qminsky_measure (param i64) (result i32)))
  (import "env" "qminsky_set_field" (func $qminsky_set_field (param i64 i32)))
  (import "env" "qminsky_step" (func $qminsky_step (param i64 f64 f64)))
  (import "env" "zero_bodies" (func $zero_bodies (param ) (result i32)))
  (import "env" "zero_field" (func $zero_field (param ) (result i32)))
  (func $game_physics$add_fields (type $t0) (param $a i32) (param $b i32) (result i32)
    local.get $a
    local.get $b
    call $add_arrays
    return
  )
  (func $game_physics$apply_gravity (type $t1) (param $body i32) (param $dt f64) (param $gravity i32) (result i32)
    (local $new_vel__v7 i32)
    (local $__st7 i32)
    local.get $body
    i32.load
    global.get $BODY_TYPE_DYNAMIC
    i32.eq
    if
    local.get $body
    i32.load offset=8
    local.get $gravity
    local.get $dt
    call $game_physics$vec2_mul_scalar
    call $game_physics$vec2_add
    local.set $new_vel__v7
    i32.const 56
    call $alloc
    local.set $__st7
    local.get $__st7
    local.get $body
    i32.load
    i32.store
    local.get $__st7
    local.get $body
    i32.load offset=4
    i32.store offset=4
    local.get $__st7
    local.get $new_vel__v7
    i32.store offset=8
    local.get $__st7
    local.get $body
    f64.load offset=16
    f64.store offset=16
    local.get $__st7
    local.get $body
    f64.load offset=24
    f64.store offset=24
    local.get $__st7
    local.get $body
    f64.load offset=32
    f64.store offset=32
    local.get $__st7
    local.get $body
    f64.load offset=40
    f64.store offset=40
    local.get $__st7
    local.get $body
    f64.load offset=48
    f64.store offset=48
    local.get $__st7
    return
    else
    local.get $body
    return
    end
    unreachable
  )
  (func $game_physics$compute_observables (type $t2) (param $field i32) (result i32)
    local.get $field
    call $fast_observables
    return
  )
  (func $game_physics$detect_collision (type $t0) (param $a i32) (param $b i32) (result i32)
    (local $delta__v8 i32)
    (local $dist__v9 f64)
    (local $min_dist__v10 f64)
    (local $normal__v11 i32)
    (local $penetration__v12 f64)
    (local $point__v13 i32)
    (local $__st8 i32)
    (local $__st9 i32)
    (local $__st10 i32)
    (local $__st11 i32)
    local.get $b
    i32.load offset=4
    local.get $a
    i32.load offset=4
    call $game_physics$vec2_sub
    local.set $delta__v8
    local.get $delta__v8
    call $game_physics$vec2_norm
    local.set $dist__v9
    local.get $a
    f64.load offset=32
    local.get $b
    f64.load offset=32
    f64.add
    local.set $min_dist__v10
    local.get $dist__v9
    local.get $min_dist__v10
    f64.lt
    if (result i32)
    local.get $dist__v9
    f64.const 1e-06
    f64.gt
    i32.const 0
    i32.ne
    else
    i32.const 0
    end
    if
    local.get $delta__v8
    call $game_physics$vec2_normalized
    local.set $normal__v11
    local.get $min_dist__v10
    local.get $dist__v9
    f64.sub
    local.set $penetration__v12
    local.get $a
    i32.load offset=4
    local.get $normal__v11
    local.get $a
    f64.load offset=32
    call $game_physics$vec2_mul_scalar
    call $game_physics$vec2_add
    local.set $point__v13
    i32.const 24
    call $alloc
    local.set $__st8
    local.get $__st8
    i32.const 0
    i32.store
    local.get $__st8
    i32.const 1
    i32.store offset=4
    local.get $__st8
    local.get $point__v13
    i32.store offset=8
    local.get $__st8
    local.get $normal__v11
    i32.store offset=12
    local.get $__st8
    local.get $penetration__v12
    f64.store offset=16
    local.get $__st8
    return
    else
    i32.const 24
    call $alloc
    local.set $__st9
    local.get $__st9
    i32.const 0
    i32.store
    local.get $__st9
    i32.const 0
    i32.store offset=4
    local.get $__st9
    i32.const 16
    call $alloc
    local.set $__st10
    local.get $__st10
    f64.const 0.0
    f64.store
    local.get $__st10
    f64.const 0.0
    f64.store offset=8
    local.get $__st10
    i32.store offset=8
    local.get $__st9
    i32.const 16
    call $alloc
    local.set $__st11
    local.get $__st11
    f64.const 0.0
    f64.store
    local.get $__st11
    f64.const 0.0
    f64.store offset=8
    local.get $__st11
    i32.store offset=12
    local.get $__st9
    f64.const 0.0
    f64.store offset=16
    local.get $__st9
    return
    end
    unreachable
  )
  (func $game_physics$field_from_bodies (type $t0) (param $bodies i32) (param $count i32) (result i32)
    local.get $bodies
    local.get $count
    call $build_field
    return
  )
  (func $game_physics$gaussian_field (type $t3) (param $center i32) (param $weight f64) (result i32)
    (local $lat__v6 i32)
    local.get $center
    call $game_physics$world_to_lattice
    local.set $lat__v6
    local.get $lat__v6
    f64.load
    local.get $lat__v6
    f64.load offset=8
    local.get $weight
    call $gaussian_kernel
    return
  )
  (func $game_physics$get_ai_threat (type $t2) (param $obs i32) (result i32)
    local.get $obs
    call $ai_threat
    return
  )
  (func $game_physics$get_shader_uniform (type $t4) (param $h i64) (result i32)
    (local $obs__v32 i32)
    local.get $h
    call $qminsky_measure
    local.set $obs__v32
    local.get $obs__v32
    call $game_physics$pack_shader_uniform
    return
  )
  (func $game_physics$integrate_position (type $t3) (param $body i32) (param $dt f64) (result i32)
    (local $new_pos__v26 i32)
    (local $__st16 i32)
    local.get $body
    i32.load
    global.get $BODY_TYPE_DYNAMIC
    i32.eq
    if (result i32)
    i32.const 1
    else
    local.get $body
    i32.load
    global.get $BODY_TYPE_KINEMATIC
    i32.eq
    i32.const 0
    i32.ne
    end
    if
    local.get $body
    i32.load offset=4
    local.get $body
    i32.load offset=8
    local.get $dt
    call $game_physics$vec2_mul_scalar
    call $game_physics$vec2_add
    local.set $new_pos__v26
    i32.const 56
    call $alloc
    local.set $__st16
    local.get $__st16
    local.get $body
    i32.load
    i32.store
    local.get $__st16
    local.get $new_pos__v26
    i32.store offset=4
    local.get $__st16
    local.get $body
    i32.load offset=8
    i32.store offset=8
    local.get $__st16
    local.get $body
    f64.load offset=16
    f64.store offset=16
    local.get $__st16
    local.get $body
    f64.load offset=24
    f64.store offset=24
    local.get $__st16
    local.get $body
    f64.load offset=32
    f64.store offset=32
    local.get $__st16
    local.get $body
    f64.load offset=40
    f64.store offset=40
    local.get $__st16
    local.get $body
    f64.load offset=48
    f64.store offset=48
    local.get $__st16
    return
    else
    local.get $body
    return
    end
    unreachable
  )
  (func $game_physics$lattice_to_world (type $t2) (param $lat i32) (result i32)
    (local $wx__v4 f64)
    (local $wy__v5 f64)
    (local $__st6 i32)
    local.get $lat
    f64.load
    f64.const 36.0
    f64.div
    f64.const 20.0
    f64.mul
    f64.const 10.0
    f64.sub
    local.set $wx__v4
    local.get $lat
    f64.load offset=8
    f64.const 72.0
    f64.div
    f64.const 20.0
    f64.mul
    f64.const 10.0
    f64.sub
    local.set $wy__v5
    i32.const 16
    call $alloc
    local.set $__st6
    local.get $__st6
    local.get $wx__v4
    f64.store
    local.get $__st6
    local.get $wy__v5
    f64.store offset=8
    local.get $__st6
    return
  )
  (func $game_physics$main (type $t5) (result i32)
    (local $h__v33 i64)
    (local $__st29 i32)
    (local $__st30 i32)
    (local $engine__v34 i32)
    (local $current_engine__v35 i32)
    (local $bodies__v36 i32)
    (local $__lval31 i32)
    (local $__base32 i32)
    (local $__idx33 i32)
    (local $__st34 i32)
    (local $__st35 i32)
    (local $__st36 i32)
    (local $__lval37 i32)
    (local $__lval38 i32)
    (local $__base39 i32)
    (local $__idx40 i32)
    (local $__st41 i32)
    (local $__st42 i32)
    (local $__st43 i32)
    (local $__lval44 i32)
    (local $frame__v37 i32)
    (local $range_end_0 i32)
    (local $result__v38 i32)
    (local $obs__v39 i32)
    (local $uniform__v40 i32)
    (local $threat__v41 i32)
    call $heap_reset
    global.get $LATTICE_NX
    global.get $LATTICE_NY
    call $qminsky_init
    local.set $h__v33
    i32.const 20
    call $alloc
    local.set $__st29
    local.get $__st29
    f64.const 1.0
    f64.const 60.0
    f64.div
    f64.store
    local.get $__st29
    i32.const 16
    call $alloc
    local.set $__st30
    local.get $__st30
    f64.const 0.0
    f64.store
    local.get $__st30
    f64.const 9.81
    f64.neg
    f64.store offset=8
    local.get $__st30
    i32.store offset=8
    local.get $__st29
    i32.const 0
    i32.store offset=12
    local.get $__st29
    call $zero_field
    i32.store offset=16
    local.get $__st29
    local.set $engine__v34
    local.get $h__v33
    call $zero_field
    call $qminsky_set_field
    local.get $engine__v34
    local.set $current_engine__v35
    call $zero_bodies
    local.set $bodies__v36
    local.get $bodies__v36
    local.set $__base32
    i32.const 0
    local.set $__idx33
    local.get $__idx33
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx33
    local.get $__base32
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base32
    i32.const 4
    i32.add
    local.get $__idx33
    i32.const 4
    i32.mul
    i32.add
    local.set $__lval31
    local.get $__lval31
    i32.const 56
    call $alloc
    local.set $__st34
    local.get $__st34
    global.get $BODY_TYPE_STATIC
    i32.store
    local.get $__st34
    i32.const 16
    call $alloc
    local.set $__st35
    local.get $__st35
    f64.const 0.0
    f64.store
    local.get $__st35
    f64.const 9.0
    f64.neg
    f64.store offset=8
    local.get $__st35
    i32.store offset=4
    local.get $__st34
    i32.const 16
    call $alloc
    local.set $__st36
    local.get $__st36
    f64.const 0.0
    f64.store
    local.get $__st36
    f64.const 0.0
    f64.store offset=8
    local.get $__st36
    i32.store offset=8
    local.get $__st34
    f64.const 0.0
    f64.store offset=16
    local.get $__st34
    f64.const 0.0
    f64.store offset=24
    local.get $__st34
    f64.const 10.0
    f64.store offset=32
    local.get $__st34
    f64.const 0.3
    f64.store offset=40
    local.get $__st34
    f64.const 0.3
    f64.store offset=48
    local.get $__st34
    i32.store
    local.get $current_engine__v35
    local.set $__lval37
    local.get $__lval37
    i32.const 1
    i32.store offset=12
    local.get $bodies__v36
    local.set $__base39
    i32.const 1
    local.set $__idx40
    local.get $__idx40
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx40
    local.get $__base39
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base39
    i32.const 4
    i32.add
    local.get $__idx40
    i32.const 4
    i32.mul
    i32.add
    local.set $__lval38
    local.get $__lval38
    i32.const 56
    call $alloc
    local.set $__st41
    local.get $__st41
    global.get $BODY_TYPE_DYNAMIC
    i32.store
    local.get $__st41
    i32.const 16
    call $alloc
    local.set $__st42
    local.get $__st42
    f64.const 0.0
    f64.store
    local.get $__st42
    f64.const 5.0
    f64.store offset=8
    local.get $__st42
    i32.store offset=4
    local.get $__st41
    i32.const 16
    call $alloc
    local.set $__st43
    local.get $__st43
    f64.const 0.0
    f64.store
    local.get $__st43
    f64.const 0.0
    f64.store offset=8
    local.get $__st43
    i32.store offset=8
    local.get $__st41
    f64.const 1.0
    f64.store offset=16
    local.get $__st41
    f64.const 0.4
    f64.store offset=24
    local.get $__st41
    f64.const 0.5
    f64.store offset=32
    local.get $__st41
    f64.const 0.8
    f64.store offset=40
    local.get $__st41
    f64.const 0.3
    f64.store offset=48
    local.get $__st41
    i32.store
    local.get $current_engine__v35
    local.set $__lval44
    local.get $__lval44
    i32.const 2
    i32.store offset=12
    i32.const 0
    local.set $frame__v37
    i32.const 180
    local.set $range_end_0
    loop $for_1
    block $for_end_1
    local.get $frame__v37
    local.get $range_end_0
    i32.ge_s
    br_if $for_end_1
    local.get $current_engine__v35
    local.get $bodies__v36
    call $game_physics$physics_step
    local.set $result__v38
    local.get $result__v38
    i32.load
    local.set $current_engine__v35
    local.get $result__v38
    i32.load offset=4
    local.set $bodies__v36
    local.get $h__v33
    local.get $current_engine__v35
    i32.load offset=16
    call $qminsky_set_field
    local.get $h__v33
    local.get $current_engine__v35
    f64.load
    call $game_physics$qminsky_evolve
    local.set $obs__v39
    local.get $h__v33
    call $game_physics$get_shader_uniform
    local.set $uniform__v40
    local.get $frame__v37
    i32.const 10
    i32.rem_s
    i32.const 0
    i32.eq
    if
    local.get $obs__v39
    call $game_physics$get_ai_threat
    local.set $threat__v41
    end
    local.get $frame__v37
    i32.const 1
    i32.add
    local.set $frame__v37
    br $for_1
    end
    end
    i32.const 0
    return
  )
  (func $game_physics$pack_shader_uniform (type $t2) (param $obs i32) (result i32)
    local.get $obs
    call $pack_uniform
    return
  )
  (func $game_physics$physics_step (type $t0) (param $engine i32) (param $bodies i32) (result i32)
    (local $new_bodies__v27 i32)
    (local $i__v28 i32)
    (local $range_end_0 i32)
    (local $__lval17 i32)
    (local $__base18 i32)
    (local $__idx19 i32)
    (local $__base20 i32)
    (local $__idx21 i32)
    (local $i__v29 i32)
    (local $range_end_2 i32)
    (local $__lval22 i32)
    (local $__base23 i32)
    (local $__idx24 i32)
    (local $__base25 i32)
    (local $__idx26 i32)
    (local $field__v30 i32)
    (local $__st27 i32)
    (local $new_engine__v31 i32)
    (local $__st28 i32)
    local.get $bodies
    local.set $new_bodies__v27
    i32.const 0
    local.set $i__v28
    local.get $engine
    i32.load offset=12
    local.set $range_end_0
    loop $for_1
    block $for_end_1
    local.get $i__v28
    local.get $range_end_0
    i32.ge_s
    br_if $for_end_1
    local.get $new_bodies__v27
    local.set $__base18
    local.get $i__v28
    local.set $__idx19
    local.get $__idx19
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx19
    local.get $__base18
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base18
    i32.const 4
    i32.add
    local.get $__idx19
    i32.const 4
    i32.mul
    i32.add
    local.set $__lval17
    local.get $__lval17
    local.get $bodies
    local.set $__base20
    local.get $i__v28
    local.set $__idx21
    local.get $__idx21
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx21
    local.get $__base20
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base20
    i32.const 4
    i32.add
    local.get $__idx21
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get $engine
    f64.load
    local.get $engine
    i32.load offset=8
    call $game_physics$apply_gravity
    i32.store
    local.get $i__v28
    i32.const 1
    i32.add
    local.set $i__v28
    br $for_1
    end
    end
    i32.const 0
    local.set $i__v29
    local.get $engine
    i32.load offset=12
    local.set $range_end_2
    loop $for_3
    block $for_end_3
    local.get $i__v29
    local.get $range_end_2
    i32.ge_s
    br_if $for_end_3
    local.get $new_bodies__v27
    local.set $__base23
    local.get $i__v29
    local.set $__idx24
    local.get $__idx24
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx24
    local.get $__base23
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base23
    i32.const 4
    i32.add
    local.get $__idx24
    i32.const 4
    i32.mul
    i32.add
    local.set $__lval22
    local.get $__lval22
    local.get $new_bodies__v27
    local.set $__base25
    local.get $i__v29
    local.set $__idx26
    local.get $__idx26
    i32.const 0
    i32.lt_s
    if
    unreachable
    end
    local.get $__idx26
    local.get $__base25
    i32.load
    i32.ge_s
    if
    unreachable
    end
    local.get $__base25
    i32.const 4
    i32.add
    local.get $__idx26
    i32.const 4
    i32.mul
    i32.add
    i32.load
    local.get $engine
    f64.load
    call $game_physics$integrate_position
    i32.store
    local.get $i__v29
    i32.const 1
    i32.add
    local.set $i__v29
    br $for_3
    end
    end
    local.get $new_bodies__v27
    local.get $engine
    i32.load offset=12
    call $game_physics$field_from_bodies
    local.set $field__v30
    i32.const 20
    call $alloc
    local.set $__st27
    local.get $__st27
    local.get $engine
    f64.load
    f64.store
    local.get $__st27
    local.get $engine
    i32.load offset=8
    i32.store offset=8
    local.get $__st27
    local.get $engine
    i32.load offset=12
    i32.store offset=12
    local.get $__st27
    local.get $field__v30
    i32.store offset=16
    local.get $__st27
    local.set $new_engine__v31
    i32.const 8
    call $alloc
    local.set $__st28
    local.get $__st28
    local.get $new_engine__v31
    i32.store
    local.get $__st28
    local.get $new_bodies__v27
    i32.store offset=4
    local.get $__st28
    return
  )
  (func $game_physics$qminsky_evolve (type $t6) (param $h i64) (param $dt f64) (result i32)
    local.get $h
    local.get $dt
    local.get $dt
    f64.const 0.1
    f64.mul
    call $qminsky_step
    local.get $h
    f64.const 1.0
    call $qminsky_cinc
    local.get $h
    call $qminsky_measure
    return
  )
  (func $game_physics$resolve_collision (type $t7) (param $a i32) (param $b i32) (param $contact i32) (result i32)
    (local $rel_vel__v14 i32)
    (local $vel_along_normal__v15 f64)
    (local $__st12 i32)
    (local $e__v16 f64)
    (local $inv_mass_a__v17 f64)
    (local $inv_mass_b__v18 f64)
    (local $j__v19 f64)
    (local $impulse__v20 i32)
    (local $new_vel_a__v21 i32)
    (local $new_vel_b__v22 i32)
    (local $correction__v23 i32)
    (local $new_pos_a__v24 i32)
    (local $new_pos_b__v25 i32)
    (local $__st13 i32)
    (local $__st14 i32)
    (local $__st15 i32)
    local.get $b
    i32.load offset=8
    local.get $a
    i32.load offset=8
    call $game_physics$vec2_sub
    local.set $rel_vel__v14
    local.get $rel_vel__v14
    local.get $contact
    i32.load offset=12
    call $game_physics$vec2_dot
    local.set $vel_along_normal__v15
    local.get $vel_along_normal__v15
    f64.const 0.0
    f64.gt
    if
    i32.const 8
    call $alloc
    local.set $__st12
    local.get $__st12
    local.get $a
    i32.store
    local.get $__st12
    local.get $b
    i32.store offset=4
    local.get $__st12
    return
    end
    local.get $a
    f64.load offset=40
    local.get $b
    f64.load offset=40
    f64.min
    local.set $e__v16
    local.get $a
    f64.load offset=16
    f64.const 0.0
    f64.eq
    if (result f64)
    f64.const 0.0
    else
    f64.const 1.0
    local.get $a
    f64.load offset=16
    f64.div
    end
    local.set $inv_mass_a__v17
    local.get $b
    f64.load offset=16
    f64.const 0.0
    f64.eq
    if (result f64)
    f64.const 0.0
    else
    f64.const 1.0
    local.get $b
    f64.load offset=16
    f64.div
    end
    local.set $inv_mass_b__v18
    f64.const 1.0
    local.get $e__v16
    f64.add
    f64.neg
    local.get $vel_along_normal__v15
    f64.mul
    local.get $inv_mass_a__v17
    local.get $inv_mass_b__v18
    f64.add
    f64.div
    local.set $j__v19
    local.get $contact
    i32.load offset=12
    local.get $j__v19
    call $game_physics$vec2_mul_scalar
    local.set $impulse__v20
    local.get $a
    i32.load offset=8
    local.get $impulse__v20
    local.get $inv_mass_a__v17
    call $game_physics$vec2_mul_scalar
    call $game_physics$vec2_sub
    local.set $new_vel_a__v21
    local.get $b
    i32.load offset=8
    local.get $impulse__v20
    local.get $inv_mass_b__v18
    call $game_physics$vec2_mul_scalar
    call $game_physics$vec2_add
    local.set $new_vel_b__v22
    local.get $contact
    i32.load offset=12
    local.get $contact
    f64.load offset=16
    f64.const 0.5
    f64.mul
    call $game_physics$vec2_mul_scalar
    local.set $correction__v23
    local.get $a
    i32.load
    global.get $BODY_TYPE_DYNAMIC
    i32.eq
    if (result i32)
    local.get $a
    i32.load offset=4
    local.get $correction__v23
    call $game_physics$vec2_sub
    else
    local.get $a
    i32.load offset=4
    end
    local.set $new_pos_a__v24
    local.get $b
    i32.load
    global.get $BODY_TYPE_DYNAMIC
    i32.eq
    if (result i32)
    local.get $b
    i32.load offset=4
    local.get $correction__v23
    call $game_physics$vec2_add
    else
    local.get $b
    i32.load offset=4
    end
    local.set $new_pos_b__v25
    i32.const 8
    call $alloc
    local.set $__st13
    local.get $__st13
    i32.const 56
    call $alloc
    local.set $__st14
    local.get $__st14
    local.get $a
    i32.load
    i32.store
    local.get $__st14
    local.get $new_pos_a__v24
    i32.store offset=4
    local.get $__st14
    local.get $new_vel_a__v21
    i32.store offset=8
    local.get $__st14
    local.get $a
    f64.load offset=16
    f64.store offset=16
    local.get $__st14
    local.get $a
    f64.load offset=24
    f64.store offset=24
    local.get $__st14
    local.get $a
    f64.load offset=32
    f64.store offset=32
    local.get $__st14
    local.get $a
    f64.load offset=40
    f64.store offset=40
    local.get $__st14
    local.get $a
    f64.load offset=48
    f64.store offset=48
    local.get $__st14
    i32.store
    local.get $__st13
    i32.const 56
    call $alloc
    local.set $__st15
    local.get $__st15
    local.get $b
    i32.load
    i32.store
    local.get $__st15
    local.get $new_pos_b__v25
    i32.store offset=4
    local.get $__st15
    local.get $new_vel_b__v22
    i32.store offset=8
    local.get $__st15
    local.get $b
    f64.load offset=16
    f64.store offset=16
    local.get $__st15
    local.get $b
    f64.load offset=24
    f64.store offset=24
    local.get $__st15
    local.get $b
    f64.load offset=32
    f64.store offset=32
    local.get $__st15
    local.get $b
    f64.load offset=40
    f64.store offset=40
    local.get $__st15
    local.get $b
    f64.load offset=48
    f64.store offset=48
    local.get $__st15
    i32.store offset=4
    local.get $__st13
    return
  )
  (func $game_physics$vec2_add (type $t0) (param $a i32) (param $b i32) (result i32)
    (local $__st0 i32)
    i32.const 16
    call $alloc
    local.set $__st0
    local.get $__st0
    local.get $a
    f64.load
    local.get $b
    f64.load
    f64.add
    f64.store
    local.get $__st0
    local.get $a
    f64.load offset=8
    local.get $b
    f64.load offset=8
    f64.add
    f64.store offset=8
    local.get $__st0
    return
  )
  (func $game_physics$vec2_dot (type $t8) (param $a i32) (param $b i32) (result f64)
    local.get $a
    f64.load
    local.get $b
    f64.load
    f64.mul
    local.get $a
    f64.load offset=8
    local.get $b
    f64.load offset=8
    f64.mul
    f64.add
    return
  )
  (func $game_physics$vec2_mul_scalar (type $t3) (param $v i32) (param $s f64) (result i32)
    (local $__st2 i32)
    i32.const 16
    call $alloc
    local.set $__st2
    local.get $__st2
    local.get $v
    f64.load
    local.get $s
    f64.mul
    f64.store
    local.get $__st2
    local.get $v
    f64.load offset=8
    local.get $s
    f64.mul
    f64.store offset=8
    local.get $__st2
    return
  )
  (func $game_physics$vec2_norm (type $t9) (param $v i32) (result f64)
    local.get $v
    f64.load
    local.get $v
    f64.load
    f64.mul
    local.get $v
    f64.load offset=8
    local.get $v
    f64.load offset=8
    f64.mul
    f64.add
    f64.sqrt
    return
  )
  (func $game_physics$vec2_normalized (type $t2) (param $v i32) (result i32)
    (local $n__v1 f64)
    (local $__st3 i32)
    (local $__st4 i32)
    local.get $v
    call $game_physics$vec2_norm
    local.set $n__v1
    local.get $n__v1
    f64.const 0.0
    f64.gt
    if
    i32.const 16
    call $alloc
    local.set $__st3
    local.get $__st3
    local.get $v
    f64.load
    local.get $n__v1
    f64.div
    f64.store
    local.get $__st3
    local.get $v
    f64.load offset=8
    local.get $n__v1
    f64.div
    f64.store offset=8
    local.get $__st3
    return
    else
    i32.const 16
    call $alloc
    local.set $__st4
    local.get $__st4
    f64.const 0.0
    f64.store
    local.get $__st4
    f64.const 0.0
    f64.store offset=8
    local.get $__st4
    return
    end
    unreachable
  )
  (func $game_physics$vec2_sub (type $t0) (param $a i32) (param $b i32) (result i32)
    (local $__st1 i32)
    i32.const 16
    call $alloc
    local.set $__st1
    local.get $__st1
    local.get $a
    f64.load
    local.get $b
    f64.load
    f64.sub
    f64.store
    local.get $__st1
    local.get $a
    f64.load offset=8
    local.get $b
    f64.load offset=8
    f64.sub
    f64.store offset=8
    local.get $__st1
    return
  )
  (func $game_physics$world_to_lattice (type $t2) (param $pos i32) (result i32)
    (local $lx__v2 f64)
    (local $ly__v3 f64)
    (local $__st5 i32)
    local.get $pos
    f64.load
    f64.const 10.0
    f64.add
    f64.const 20.0
    f64.div
    f64.const 36.0
    f64.mul
    local.set $lx__v2
    local.get $pos
    f64.load offset=8
    f64.const 10.0
    f64.add
    f64.const 20.0
    f64.div
    f64.const 72.0
    f64.mul
    local.set $ly__v3
    i32.const 16
    call $alloc
    local.set $__st5
    local.get $__st5
    local.get $lx__v2
    f64.store
    local.get $__st5
    local.get $ly__v3
    f64.store offset=8
    local.get $__st5
    return
  )
  (func $alloc (param $n i32) (result i32)
    (local $need i32) (local $prev i32) (local $cur i32)
    (local $next i32) (local $p i32)
    local.get $n
    i32.const 4
    i32.add
    local.set $need
    i32.const -1
    local.set $prev
    global.get $free_list
    local.set $cur
    block $scan_done
      loop $scan
        local.get $cur
        i32.const -1
        i32.eq
        br_if $scan_done
        local.get $cur
        i32.load
        local.get $need
        i32.ne
        if
          local.get $cur
          local.set $prev
          local.get $cur
          i32.const 4
          i32.add
          i32.load
          local.set $cur
          br $scan
        end
        local.get $cur
        i32.const 4
        i32.add
        i32.load
        local.set $next
        local.get $prev
        i32.const -1
        i32.eq
        if
          local.get $next
          global.set $free_list
        else
          local.get $prev
          i32.const 4
          i32.add
          local.get $next
          i32.store
        end
        local.get $cur
        i32.const 4
        i32.add
        return
      end
    end
    global.get $heap
    local.set $p
    local.get $p
    local.get $need
    i32.add
    memory.size
    i32.const 65536
    i32.mul
    i32.gt_u
    if
      local.get $p
      local.get $need
      i32.add
      memory.size
      i32.const 65536
      i32.mul
      i32.sub
      i32.const 65535
      i32.add
      i32.const 65536
      i32.div_u
      memory.grow
      i32.const -1
      i32.eq
      if
        unreachable
      end
    end
    local.get $p
    local.get $need
    i32.store
    local.get $p
    local.get $need
    i32.add
    global.set $heap
    local.get $p
    i32.const 4
    i32.add
  )
  (func $free (param $payload i32)
    (local $b i32)
    local.get $payload
    i32.const 4
    i32.sub
    local.set $b
    local.get $b
    i32.const 4
    i32.add
    global.get $free_list
    i32.store
    local.get $b
    global.set $free_list
  )
  (func $heap_reset
    i32.const 0
    global.set $heap
    i32.const -1
    global.set $free_list
  )
  (memory 16)
  (global $heap (mut i32) (i32.const 0))
  (global $free_list (mut i32) (i32.const -1))
  (global $LATTICE_NX i32 (i32.const 37))
  (global $LATTICE_NY i32 (i32.const 73))
  (global $LATTICE_SITES i32 (i32.const 2701))
  (global $BODY_TYPE_STATIC i32 (i32.const 0))
  (global $BODY_TYPE_KINEMATIC i32 (i32.const 1))
  (global $BODY_TYPE_DYNAMIC i32 (i32.const 2))
  (global $GAUSSIAN_WIDTH f64 (f64.const 2.0))
  (global $GAUSSIAN_AMPLITUDE f64 (f64.const 1.0))
  (global $WORLD_TO_LAT f64 (f64.const 3.7))
  (global $ENTITY_MASS_PER_GAUSSIAN f64 (f64.const 14.137166941154069))
  (export "game_physics_main" (func $game_physics$main))
  (export "memory" (memory 0))
)