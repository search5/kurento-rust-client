<xsl:stylesheet version="3.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:xs="http://www.w3.org/2001/XMLSchema"
  xmlns:map="http://www.w3.org/2005/xpath-functions/map"
  xmlns:array="http://www.w3.org/2005/xpath-functions/array"
  xmlns:kmd="http://kurento.org/kmd"
  expand-text="yes">

<!-- ============================================================
     Rust-specific functions
     (kmd:snake, kmd:cap are in common/functions.xsl)
     ============================================================ -->

<!-- kmd type -> Rust type -->
<xsl:function name="kmd:rstype" as="xs:string">
  <xsl:param name="type" as="xs:string"/>
  <xsl:choose>
    <xsl:when test="$type = 'String'">String</xsl:when>
    <xsl:when test="$type = 'boolean'">bool</xsl:when>
    <xsl:when test="$type = 'int'">i32</xsl:when>
    <xsl:when test="$type = 'int64'">i64</xsl:when>
    <xsl:when test="$type = 'float'">f32</xsl:when>
    <xsl:when test="$type = 'double'">f64</xsl:when>
    <xsl:when test="$type = 'void'">()</xsl:when>
    <xsl:when test="ends-with($type, '[]')">
      <xsl:value-of select="'Vec&lt;' || kmd:rstype(substring($type, 1, string-length($type) - 2)) || '&gt;'"/>
    </xsl:when>
    <xsl:when test="contains($type, '&lt;&gt;')">
      <xsl:value-of select="'std::collections::HashMap&lt;String, ' || kmd:rstype(substring-before($type, '&lt;&gt;')) || '&gt;'"/>
    </xsl:when>
    <xsl:otherwise><xsl:value-of select="$type"/></xsl:otherwise>
  </xsl:choose>
</xsl:function>

<!-- Optional wrapper -->
<xsl:function name="kmd:rstype_opt" as="xs:string">
  <xsl:param name="type" as="xs:string"/>
  <xsl:param name="optional" as="xs:boolean"/>
  <xsl:choose>
    <xsl:when test="$optional">
      <xsl:value-of select="concat('Option&lt;', kmd:rstype($type), '&gt;')"/>
    </xsl:when>
    <xsl:otherwise><xsl:value-of select="kmd:rstype($type)"/></xsl:otherwise>
  </xsl:choose>
</xsl:function>

<!-- remoteClass type reference -> String (object_id) -->
<xsl:function name="kmd:rs_field_type" as="xs:string">
  <xsl:param name="type" as="xs:string"/>
  <xsl:param name="remote_names" as="xs:string*"/>
  <xsl:param name="optional" as="xs:boolean"/>
  <xsl:variable name="base" select="if (ends-with($type, '[]')) then substring($type, 1, string-length($type) - 2) else $type"/>
  <xsl:choose>
    <xsl:when test="$base = $remote_names">
      <xsl:value-of select="kmd:rstype_opt('String', $optional)"/>
    </xsl:when>
    <xsl:otherwise>
      <xsl:value-of select="kmd:rstype_opt($type, $optional)"/>
    </xsl:otherwise>
  </xsl:choose>
</xsl:function>

<!-- doc -> Rust /// comments -->
<xsl:function name="kmd:rsdoc" as="xs:string">
  <xsl:param name="doc" as="xs:string"/>
  <xsl:param name="indent" as="xs:string"/>
  <xsl:choose>
    <xsl:when test="$doc = ''"><xsl:value-of select="''"/></xsl:when>
    <xsl:otherwise>
      <xsl:variable name="lines" select="tokenize($doc, '&#xA;')"/>
      <xsl:variable name="result">
        <xsl:for-each select="$lines">
          <xsl:choose>
            <xsl:when test="normalize-space(.) = ''">
              <xsl:value-of select="$indent || '///&#xA;'"/>
            </xsl:when>
            <xsl:otherwise>
              <xsl:value-of select="$indent || '/// ' || . || '&#xA;'"/>
            </xsl:otherwise>
          </xsl:choose>
        </xsl:for-each>
      </xsl:variable>
      <xsl:value-of select="$result"/>
    </xsl:otherwise>
  </xsl:choose>
</xsl:function>

</xsl:stylesheet>
