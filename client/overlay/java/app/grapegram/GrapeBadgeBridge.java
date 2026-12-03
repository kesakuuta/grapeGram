package app.grapegram;

import android.content.Context;
import android.content.SharedPreferences;

import com.exteragram.messenger.api.dto.BadgeDTO;
import com.exteragram.messenger.api.model.ProfileStatus;
import com.exteragram.messenger.badges.BadgesController;
import com.exteragram.messenger.badges.source.BadgeInfo;

import org.telegram.messenger.MessagesController;
import org.telegram.messenger.NotificationCenter;
import org.telegram.messenger.Utilities;
import org.telegram.messenger.UserConfig;
import org.telegram.messenger.UserObject;
import org.telegram.tgnet.TLRPC;

import java.util.Collections;
import java.util.HashSet;
import java.util.Set;

/** Feeds the verified grapeGram list into the badge engine already present in exteraless. */
public final class GrapeBadgeBridge {

    private static final long GRAPEGRAM = 5449476181864779205L;
    private static final long FOUNDER = 5220045200780458122L;
    private static final long DEVELOPER = 5411229175971322671L;
    private static final long CONTRIBUTOR = 5393391313502609448L;
    private static final String PREFS = "grape_badge_bridge";
    private static final String KEY_SYNCED_IDS = "synced_user_ids";

    private GrapeBadgeBridge() {
    }

    /** Refreshes the signed list on app startup, then applies the verified cache. */
    public static void syncAsync(Context context) {
        final Context appContext = context.getApplicationContext();
        Utilities.globalQueue.postRunnable(() -> {
            GrapeBadges.load(appContext, true);
            sync(appContext);
        });
    }

    /** Applies an already refreshed cache without making a duplicate network request. */
    public static void syncCachedAsync(Context context) {
        final Context appContext = context.getApplicationContext();
        Utilities.globalQueue.postRunnable(() -> sync(appContext));
    }

    public static synchronized void sync(Context context) {
        GrapeBadges.Result result = GrapeBadges.load(context, false);
        if (!result.ok) {
            return;
        }

        // Remove only entries previously installed by grapeGram. ApiBadgeSource is
        // shared with the host client, so clearing the entire source would erase
        // badges owned by other integrations.
        SharedPreferences prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        Set<String> previousIds = new HashSet<>(
                prefs.getStringSet(KEY_SYNCED_IDS, Collections.<String>emptySet()));
        Set<String> nextIds = new HashSet<>();
        for (String previousId : previousIds) {
            try {
                long id = Long.parseLong(previousId);
                BadgeInfo existing = BadgesController.INSTANCE.getApiBadgeSource().getInfo(id);
                if (existing != null && (isGrapeGramDocument(existing.getBadge().getDocumentId())
                        || isGrapeGramBadgeText(existing.getBadge().getText()))) {
                    BadgesController.INSTANCE.getApiBadgeSource().put(id, null);
                }
            } catch (RuntimeException ignored) {
                // Ignore malformed IDs from an older local cache.
            }
        }

        for (GrapeBadges.Entry entry : result.entries) {
            if (!entry.enabled || !isKnownBadge(entry.badge)) {
                continue;
            }
            final long id;
            try {
                id = Long.parseLong(entry.userId);
                if (id <= 0) {
                    continue;
                }
            } catch (NumberFormatException ignored) {
                continue;
            }

            long documentId = documentId(entry.badge);
            ProfileStatus status = "developer".equals(entry.badge)
                    ? ProfileStatus.DEVELOPER : ProfileStatus.SUPPORTER;
            BadgesController.INSTANCE.getApiBadgeSource().put(id,
                    new BadgeInfo(new BadgeDTO(documentId, badgeText(id, entry.badge)), status, false));
            nextIds.add(Long.toString(id));
        }
        prefs.edit().putStringSet(KEY_SYNCED_IDS, nextIds).apply();

        NotificationCenter.getInstance(UserConfig.selectedAccount).postNotificationName(
                NotificationCenter.updateInterfaces, MessagesController.UPDATE_MASK_EMOJI_STATUS);
    }

    private static String badgeText(long userId, String badge) {
        TLRPC.User user = MessagesController.getInstance(UserConfig.selectedAccount).getUser(userId);
        String subject = "Пользователь";
        if (user != null && user.username != null && !user.username.isEmpty()) {
            subject = "@" + user.username;
        } else if (user != null) {
            String name = UserObject.getUserName(user);
            if (name != null && !name.isEmpty()) subject = name;
        }
        if ("founder".equals(badge) || "owner".equals(badge) || "owners_badge".equals(badge)) {
            return subject + " — основатель grapeGram!";
        }
        if ("developer".equals(badge)) {
            return subject + " помогает разрабатывать grapeGram!";
        }
        if ("contributor".equals(badge)) {
            return subject + " внёс вклад в grapeGram!";
        }
        return subject + " поддержал разработку grapeGram!";
    }

    private static boolean isKnownBadge(String badge) {
        return "grapegram".equals(badge) || "founder".equals(badge) || "owner".equals(badge)
                || "owners_badge".equals(badge) || "developer".equals(badge)
                || "contributor".equals(badge) || "supporter".equals(badge);
    }

    private static boolean isGrapeGramBadgeText(String text) {
        return text != null && (text.endsWith("— основатель grapeGram!")
                || text.endsWith("помогает разрабатывать grapeGram!")
                || text.endsWith("внёс вклад в grapeGram!")
                || text.endsWith("поддержал разработку grapeGram!"));
    }

    private static boolean isGrapeGramDocument(long documentId) {
        return documentId == GRAPEGRAM || documentId == FOUNDER
                || documentId == DEVELOPER || documentId == CONTRIBUTOR;
    }

    private static long documentId(String badge) {
        // Badge art is rendered from grapeGram's bundled drawable, not borrowed
        // animated-emoji document IDs from another client.
        return 0L;
    }
}
