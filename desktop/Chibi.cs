using System;
using static M;

/// A little person: big head, short legs, long hair and a hat. Uses the same joints as the animals (fl and fr are hands, hl and hr are feet).
sealed partial class Rig
{
    enum Paint { plain, sock, cuff, crown, under }
    V4 tint;                    // colour and piece for the bones that follow
    void Piece(int n, string rgb) { var c = Style.Vec(rgb); tint = new V4(c.x, c.y, c.z, n); }
    void Bone(V3 a, float ra, V3 b, float rb, Part part = Part.body, float k = 0, V3? up = null, float t0 = 0, float t1 = 1, Paint paint = Paint.plain)
    {
        Add(a, ra, b, rb, part, k, up, t0, t1, (float)paint); var q = o.prims[^1]; q.tint = tint; o.prims[^1] = q;
    }

    RigFrame Chibi(Style s, EyeMode eyes, float spinner, float time, float shadow)
    {
        pivot = 36; hs = s.head; const string ink = "2B1B20", navy = "1E2A5A", glove = "4B2E28", gold = "F0BE4A";
        float cyaw = cos(pose.headYaw), syaw = sin(pose.headYaw), cp = cos(pose.headPitch), sp = sin(pose.headPitch), cr = cos(pose.headRoll), sr = sin(pose.headRoll);
        F = new V3(cyaw * cp, syaw * cp, sp); V3 L0 = new V3(-syaw, cyaw, 0), U0 = V3.Cross(F, L0); L = L0 * cr + U0 * sr; U = U0 * cr - L0 * sr;
        const float R = 24; float shut = 1 - pose.tuck * 0.4f;
        V3 Floor(V3 v, float r) { if (!rolling) v.z = max(v.z, r); return v; }

        // Head and hair are one piece. The hair hangs straight down, sways, and flies back when running.
        Piece(1, s.fur); Bone(H(-1, 0, 0), R * hs, H(1, 0, -2), R * 0.98f * hs, Part.head, 0, U);
        float len = 46 * s.tail * shut, blow = min(1, wind);
        for (int i = -2; i <= 2; i++)
        {
            float wave = sin(time * (2 + 9 * blow) + i * 0.9f), side = i * 0.5f; V3 root = H(-9 + 5 * abs(side), side * 19, 0);
            V3 fall = V3.Mix(new V3(-0.10f, side * 0.10f + pose.tailSide * 0.12f, -1), new V3(-1, side * 0.25f, -0.35f), blow * 0.8f).Unit;
            V3 mid = Floor(root + fall * (len * 0.5f) + new V3(-2, side * 5 + wave * 0.8f, 0), 9), end = Floor(mid + (fall + new V3(-0.05f, side * 0.08f, 0.18f * blow * wave)).Unit * (len * 0.5f) + new V3(0, wave * 1.6f, 0), 7);
            var paint = abs(i) < 2 ? Paint.under : Paint.plain; Bone(root, 13 * hs, mid, 11, Part.tail, 9, paint: paint); Bone(mid, 11, end, 8, Part.tail, 9, paint: paint);
        }
        Piece(2, s.fur);
        foreach (float y in new[] { 1f, -1f }) { V3 a = H(14, y * 18, 3), b = Floor(H(13, y * 20.5f, -9), 5), c = Floor(b + new V3(-1 - 7 * blow, y * -0.5f, -11), 3); Bone(a, 2.4f, b, 3.8f, Part.ear, 3); Bone(b, 3.8f, c, 0.8f, Part.ear, 3); }
        Piece(3, s.fur); Bone(H(9, -22, 13), 3.6f, H(7, -27, 8), 2.6f, Part.ear);

        // A straw hat. It is pushed back further when the face is towards us, so that the brim frames it.
        V3 axis = (U - F * (0.12f + 0.56f * smooth(ViewDir(F).z + 0.1f))).Unit, seat = H(0, 0, -1) + axis * (17 * hs); float brim = 35 * s.ears * hs * shut;
        Piece(4, "FBFAFF"); Bone(seat, brim, seat, brim, Part.disc, 0, axis);
        Piece(5, "FFFFFF"); Bone(seat - axis * 3, 20 * hs, seat - axis * 2, 20 * hs, Part.acc, 0, axis, paint: Paint.crown);

        // Dress: a small top and eight panels that make the skirt
        V3 up = (pose.chest - pose.hip).Unit, fw = V3.Cross(new V3(0, 1, 0), up).Unit; float g = s.chub;
        Piece(6, s.fur2); Bone(pose.chest, pose.chestR * g, pose.hip, pose.hipR * g, Part.body, 0);
        for (int i = 0; i < 8; i++)
        {
            float a = (i + 0.5f) / 8 * 2 * PI, sway = sin(time * 3 + i) * 0.5f + 5 * blow * max(0, -cos(a)); V3 dir = fw * cos(a) + new V3(0, sin(a), 0);
            Bone(pose.hip + up * 6 + dir * 5 * g, 5, Floor(pose.hip - up * (6 - sway * 0.7f) + dir * (12.5f * g + sway), 4.2f), 4.2f, Part.body, 5);
        }
        V3 front = fw * (pose.chestR * g);
        Piece(7, s.accessoryColor);
        Bone(pose.chest + front * 0.75f + new V3(0, -2.5f, 0) + up * 3, 3, pose.hip + fw * (13.5f * g) + new V3(0, -3.5f, 0) - up * 0.5f, 3.6f);
        Bone(pose.chest + new V3(0, -7, 0) - fw * 2 + up * 4, 4, pose.hip - fw * (9 + 6 * blow) + new V3(0, -13 * g, 0) + up * (2 + 5 * blow), 4.5f);
        Piece(8, navy); Bone(pose.chest + front * 0.8f + new V3(0, 3, 0) + up * 3, 2, pose.hip + fw * 9 * g + new V3(0, 10 * g, 0) + up * 4, 1.8f);
        Piece(9, gold); Bone(pose.chest + front + up * 4 + fw, 2.3f, pose.chest + front + up * 4 + fw, 2.2f); 
        Piece(9, gold); V3 purse = pose.hip + fw * 11.5f * g + new V3(0, 9 * g, 0) + up * 2; Bone(purse, 1.9f, purse - up * 1.5f, 1.8f);

        // Arms: a wide sleeve and a glove. Legs: a striped sock and a shoe.
        int n = 10;
        foreach (float y in new[] { 1f, -1f })
        {
            V3 hand = y > 0 ? pose.fl : pose.fr, foot = y > 0 ? pose.hl : pose.hr, sh = pose.chest + new V3(0, y * 6.5f * g, 0) + up * 2, elbow = V3.Mix(sh, hand, 0.5f) + new V3(-1.5f, y * 1.5f, 0), wrist = V3.Mix(elbow, hand, 0.72f);
            Piece(n, s.fur2); Bone(sh, 4.8f, elbow, 5.6f, Part.foreleg, 2, t1: 0.5f, paint: Paint.cuff); Bone(elbow, 5.6f, wrist, 6.2f, Part.forelow, 2, t0: 0.5f, paint: Paint.cuff);
            Piece(n + 1, glove); Bone(hand, 4.6f, hand + (hand - elbow).Unit * 1.5f, 4.2f, Part.foreleg);
            V3 root = pose.hip + new V3(0, y * 5.2f * g, 0) - up * 3, toe = foot + new V3(4, 0, 0);
            Piece(n + 2, "FFFFFF"); Bone(root, 5.6f, foot + new V3(0, 0, 1.5f), 5, Part.hindleg, paint: Paint.sock);
            Piece(n + 3, ink); Bone(foot, 5, toe, 4.8f, Part.paw);
            o.bones.Add(new[] { Flat(sh), Flat(elbow), Flat(hand) }); o.bones.Add(new[] { Flat(root), Flat(foot), Flat(toe) }); n += 4;
        }

        var hc = Proj(World(H(0, 0, -1)));
        o.u.headC = new V4(hc, R * hs); o.u.headF = new V4(ViewDir(F), 0); o.u.headL = new V4(ViewDir(L), 0); o.u.headU = new V4(ViewDir(U), 0);
        o.u.fur = Style.Vec(s.fur); o.u.fur2 = Style.Vec(s.fur2); o.u.eye = Style.Vec(s.eye); o.u.pupil = Style.Vec(s.pupil); o.u.outline = Style.Vec(s.outline); o.u.inner = Style.Vec(s.inner); o.u.acc = Style.Vec(s.accessoryColor); o.u.line = Style.Vec(ink);
        o.u.p1 = new V4(0, 3.4f * s.outlineWidth, (int)eyes, pose.eyeOpen); o.u.p2 = new V4(pose.mouth, spinner, 0, s.eyeSize); o.u.p3 = new V4(0.17f * shadow, s.pupilSize, (int)s.animal, 0);
        o.u.view.z = o.prims.Count; o.u.view.w = time;
        o.head = new V2(hc.x, hc.y); o.earTop = new V2(hc.x, max(Flat(seat + axis * 24).y, hc.y + 20)); o.paw = Flat(V3.Mix(pose.fl, pose.fr, clamp01((pose.fr.x - pose.fl.x) / 12 + 0.5f)) + new V3(3, 0, -4));
        o.bones.Add(new[] { Flat(pose.hip), Flat(pose.chest), Flat(pose.head), Flat(seat + axis * 20) });
        return o;
    }
}

sealed partial class Animator
{
    /// The chibi's version of every move.
    Pose person()
    {
        float b = sin(time * 2.4f), w = phase * 2 * PI;
        var p = new Pose { hip = new V3(0, 0, 21), chest = new V3(0, 0, 34 + b * 0.3f), head = new V3(1, 0, 62 + b * 0.7f), fl = new V3(3, 16, 20 + b * 0.5f), fr = new V3(3, -16, 20 + b * 0.5f), hl = new V3(0, 6, 4.8f), hr = new V3(0, -6, 4.8f), headPitch = 0.12f, hipR = 10.5f, chestR = 8.5f, eyeOpen = 1, tailSide = sin(time * 1.3f) * 0.5f };
        void Sit() { p.hip = new V3(-3, 0, 12); p.chest = new V3(-1, 0, 25 + b * 0.3f); p.head = new V3(2, 0, 52.5f + b * 0.7f); p.hl = new V3(17, 7, 5); p.hr = new V3(17, -7, 5); p.fl = new V3(13, 8, 15); p.fr = new V3(13, -8, 15); }
        // On the tummy: chin on the hands and feet in the air when awake, flat out when asleep.
        void Down(bool nap)
        {
            float c = sin(time * 1.6f); p.hip = new V3(-20, 0, 11); p.chest = new V3(-7, 0, 13 + c * 0.4f); p.head = new V3(9, 0, (nap ? 24 : 32) + c * 0.6f); p.headPitch = nap ? -0.05f : 0.1f; p.headRoll = nap ? 0.32f : 0.06f; p.fl = new V3(22, 13, nap ? 5 : 9); p.fr = new V3(22, -13, nap ? 5 : 9);
            p.hl = new V3(-36, 6, nap ? 5 : 19 + 7 * sin(time * 3.4f)); p.hr = new V3(-36, -6, nap ? 5 : 19 - 7 * sin(time * 3.4f)); p.hipR = 10; p.tailSide = 0;
        }
        void Reach() { p.fl = new V3(16, 29, 60); p.fr = new V3(16, -29, 60); p.headPitch = 0.3f; }
        void Walk(float a)
        {
            p.hl += foot(phase, a, 5); p.hr += foot(phase + 0.5f, a, 5); p.lift = abs(sin(w)) * 1.6f; p.hip.y = sin(w) * 1.3f; p.head.y = -sin(w) * 1.2f; p.headRoll = sin(w) * 0.07f;
            p.fl.x += -cos(w) * a * 0.8f; p.fr.x += cos(w) * a * 0.8f; p.squash = sin(w * 2) * 0.025f; p.tailSide = sin(w) * 0.8f;
        }
        switch (act)
        {
            case Act.walk: Walk(9); break;
            case Act.run:   // leaning in, arms flung back
                p.hip = new V3(-3, 0, 22); p.chest = new V3(4, 0, 34); p.head = new V3(10, 0, 60 - cos(w * 2)); p.headPitch = 0.05f; p.hl += foot(phase, 17, 10); p.hr += foot(phase + 0.5f, 17, 10); p.lift = abs(sin(w)) * 5; p.squash = sin(w * 2) * 0.045f;
                p.fl = new V3(-17, 15, 34 + sin(w * 2) * 2.5f); p.fr = new V3(-17, -15, 34 - sin(w * 2) * 2.5f); p.headRoll = sin(w) * 0.06f; break;
            case Act.drag: Walk(8); p.chest.x = 6; p.head.x = 12; p.head.z = 58; p.fl = new V3(28, 5, 16); p.fr = new V3(28, -5, 16); break;
            case Act.sit: Sit(); break;
            case Act.loading: Sit(); p.headRoll = sin(time * 2.6f) * 0.17f; p.head.y = -sin(time * 2.6f) * 2; p.fr = new V3(17, -9, 32); break;
            case Act.lie: case Act.sleep: if (act == Act.lie ? t < 0.6f : t < 0.4f && from != Act.lie) Sit(); else Down(act == Act.sleep); break;
            case Act.wake: if (t < 0.12f) Down(true); else if (t < 0.6f) { Sit(); Reach(); p.fl.z -= 9; p.fr.z -= 9; } break;
            case Act.stretch: if (t < 1.05f) { Reach(); p.lift = 2; p.squash = 0.07f; p.head.y = sin(time * 6) * 1.5f; } break;
            case Act.purr:  // hands on the cheeks, little hops
                p.fl = new V3(21, 12, 47); p.fr = new V3(21, -12, 47); p.lift = abs(sin(time * 9)) * 4; p.headRoll = sin(time * 9) * 0.1f; break;
            case Act.meow:
                float k = smooth(t / 0.12f) * (1 - smooth((t - 0.8f) / 0.25f)); p.fl = V3.Mix(p.fl, new V3(19, 27, 50), k); p.fr = V3.Mix(p.fr, new V3(19, -27, 50), k); p.mouth = k; p.squash = 0.06f * k; p.headPitch += 0.16f * k; p.lift = k * abs(sin(t * 11)) * 3; break;
            case Act.roll:  // a ball with a hat
                p.hip = new V3(4, 0, 27); p.chest = new V3(6, 0, 33); p.head = new V3(3, 0, 40); p.headPitch = -0.3f; p.fl = new V3(17, 12, 21); p.fr = new V3(17, -12, 21); p.hl = new V3(14, 7, 13); p.hr = new V3(14, -7, 13); p.tuck = 1; p.rollY = rollAngle; break;
            case Act.fall:
                if (t < 0.8f) { p.fl = new V3(0, 29, 42); p.fr = new V3(0, -29, 42); p.hl.z += max(0, sin(t * 20)) * 6; p.hr.z += max(0, -sin(t * 20)) * 6; }
                else if (t < 2.15f) { float q = sin(time * 9) * 1.5f; p.rollY = -PI * 0.5f; p.rollX = 0.55f * viewSide; p.lift = -11; p.fl = new V3(3, 27, 44 + q); p.fr = new V3(3, -27, 44 - q); p.hl.x += 7 + q; p.hr.x += 5 - q; }
                else Sit();
                break;
            case Act.leftPaw: case Act.rightPaw: case Act.bothPaws:
                bool both = act == Act.bothPaws, l = both || act == Act.leftPaw, r = both || act == Act.rightPaw;
                if (t < Acts.Hit) { p.squash = 0.05f; p.lift = both ? 9 : 1; if (l) p.fl = new V3(21, 27, 60); if (r) p.fr = new V3(21, -27, 60); p.headPitch = 0.2f; }
                else if (t < Acts.Hit + 0.23f) { p.hip = new V3(0, 0, 19); p.chest = new V3(11, 0, 28); p.head = new V3(18, 0, 52); p.headPitch = -0.1f; if (l) p.fl = new V3(32, 5, 7); if (r) p.fr = new V3(32, -5, 7); p.squash = both ? -0.1f : -0.06f; }
                break;
        }
        return p;
    }
}
